use std::collections::{BTreeMap, HashSet};

use serde::Serialize;

use crate::ast::{Kind, Reference, AST};

use ascii_dag::{Direction, Graph, LayoutConfig, RenderOptions};
use layout::adt::dag::NodeHandle;
use layout::backends::svg::SVGWriter;
use layout::core::base::Orientation;
use layout::core::color::Color;
use layout::core::geometry::Point;
use layout::core::style::*;
use layout::std_shapes::shapes::*;
use layout::topo::layout::VisualGraph;
//use layout::topo::placer::Placer;

/// Identifies a graph declaration independently of its display name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(String);

impl NodeId {
  pub fn new(value: impl Into<String>) -> Self {
    Self(value.into())
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl std::fmt::Display for NodeId {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter.write_str(self.as_str())
  }
}

#[derive(Debug, PartialEq)]
pub struct GraphData {
  pub nodes: BTreeMap<NodeId, Entity>,
  pub connections: BTreeMap<ConnectionKey, Connection>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConnectionKey {
  kind: ConnectionType,
  from: NodeId,
  to: NodeId,
}

impl GraphData {
  pub fn from_connections(connections: Vec<Connection>) -> BTreeMap<ConnectionKey, Connection> {
    let mut graph = Self { nodes: BTreeMap::new(), connections: BTreeMap::new() };
    for connection in connections {
      graph.add_graph_connection(connection);
    }
    graph.connections
  }

  fn add_graph_connection(&mut self, connection: Connection) {
    let key = ConnectionKey {
      kind: connection.kind.clone(),
      from: connection.from.clone(),
      to: connection.to.clone(),
    };
    if let Some(existing) = self.connections.get_mut(&key) {
      for problem in connection.problematic {
        if !existing.problematic.contains(&problem) {
          existing.problematic.push(problem);
        }
      }
    } else {
      self.connections.insert(key, connection);
    }
  }
}

#[derive(Debug, PartialEq)]
pub struct Connection {
  pub kind: ConnectionType, // Dependency, Inheritance, Composition, Usage,
  pub from: NodeId,
  pub to: NodeId,
  pub problematic: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConnectionType {
  Usage,
  Inheritance,
  Composition,
}

#[derive(Debug, PartialEq)]
pub struct Entity {
  pub kind: String, // Extern, Interface, Class, Variable, Function, Type (Struct|Enum)
  pub name: String,
  pub problematic: Vec<String>,
}

pub fn to_html(ast: Vec<AST>, code: &str) -> String {
  to_html_with_references(ast, code, false)
}

/// Render an HTML visualization without removing references that resolve in scope.
pub fn to_html_full(ast: Vec<AST>, code: &str) -> String {
  to_html_with_references(ast, code, true)
}

fn to_html_with_references(ast: Vec<AST>, code: &str, full: bool) -> String {
  let ast = if full { ast } else { crate::checker::filter_references_in_scope(ast) };
  let ast = crate::checker::add_lint_errors(ast);
  let hierarchy = ast_to_hierarchy(&ast);
  let graph = remove_visual_noise(ast_to_graph(ast, code));
  let hierarchy = attach_graph_connections(hierarchy, &graph);
  let data = serde_json::to_string(&hierarchy.root)
    .expect("hierarchy data should always be serializable")
    .replace('<', "\\u003c")
    .replace('>', "\\u003e")
    .replace('&', "\\u0026");

  include_str!("assets/zoomable-circle-packing.html").replace("/*__GRAPH_DATA__*/", &data)
}

pub fn visualize(ast: Vec<AST>, code: &str) -> String {
  let ast = crate::checker::filter_references_in_scope(ast);
  let ast = crate::checker::add_lint_errors(ast);

  let mut vg = VisualGraph::new(Orientation::LeftToRight);

  let g = ast_to_graph(ast, code);
  let g = remove_visual_noise(g);
  visualize_graph_data(g, &mut vg);

  let mut svg = SVGWriter::new();
  vg.do_it(false, false, true, &mut svg);

  svg.finalize()
}

pub fn to_ascii(ast: Vec<AST>, code: &str) -> String {
  let ast = crate::checker::filter_references_in_scope(ast);
  let ast = crate::checker::add_lint_errors(ast);
  //let g = ast_to_graph(ast, code);
  let g = remove_visual_noise(ast_to_graph(ast, code));

  if g.nodes.is_empty() {
    return String::new();
  }

  let labels: Vec<_> = g.nodes.values()
      .map(|node| format!("({}) {}", node.kind, node.name))
      .collect();
  let node_ids: BTreeMap<_, _> = g.nodes.keys()
      .enumerate()
      .map(|(index, id)| (id.clone(), index + 1))
      .collect();

  let mut graph = Graph::new();
  for (id, label) in labels.iter().enumerate() {
    graph.add_node(id + 1, label.as_str());
  }
  for connection in g.connections.values() {
    if !node_ids.contains_key(&connection.from) {
      continue;
    }
    if !node_ids.contains_key(&connection.to) {
      continue;
    }
    graph.add_edge(node_ids[&connection.from], node_ids[&connection.to], None);
  }

  let mut config = LayoutConfig::standard();
  config.direction = Direction::LeftRight;
  graph.compute_layout_with_config(&config).render_string(&RenderOptions::plain())
}

pub fn to_graphviz(ast: Vec<AST>, code: &str) -> String {
  let ast = crate::checker::filter_references_in_scope(ast);
  let ast = crate::checker::add_lint_errors(ast);
  let g = ast_to_graph(ast, code);
  let g = remove_visual_noise(g);

  let mut out = "digraph Code {\n".to_string();
  out.push_str(" concentrate=True;\n");
  out.push_str(" rankdir=BT;\n\n");

  for (key, node) in g.nodes.iter() {
    out.push_str(&key.as_str().replace(":", "_"));
    out.push_str(" [");
    out.push_str("label=\"");
    out.push_str(key.as_str());
    out.push_str("\";");
    if !node.problematic.is_empty() {
      out.push_str("color=red;");
    } else {
      out.push_str("color=black;");
    }
    match node.kind.as_str() {
      "Ref" => {
        out.push_str("style=dotted;");
      }
      "V" => {
        out.push_str("shape=ellipse;");
      }
      "F" => {
        out.push_str("shape=parallelogram;");
      }
      _ => {
        out.push_str("shape=box;");
      }
    }
    out.push_str("]\n");
  }

  for con in g.connections.values() {
    out.push_str(&con.from.as_str().replace(":", "_"));
    out.push_str(" -> ");
    out.push_str(&con.to.as_str().replace(":", "_"));
    out.push_str(" [");
    if !con.problematic.is_empty() {
      out.push_str("color=red;");
    }
    match con.kind {
      ConnectionType::Composition => {
        out.push_str("arrowhead=diamond;");
      }
      ConnectionType::Usage => {
        out.push_str("style=dashed;");
      }
      ConnectionType::Inheritance => ()
    }
    out.push_str("]\n");
  }

  out.push_str("}");
  out
}

pub fn to_graphml(ast: Vec<AST>, code: &str) -> String {
  let ast = crate::checker::filter_references_in_scope(ast);
  let ast = crate::checker::add_lint_errors(ast);
  let g = ast_to_graph(ast, code);
  let g = remove_visual_noise(g);

  let mut out = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".to_string();
  out.push_str(
    r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns"
    xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
    xsi:schemaLocation="http://graphml.graphdrawing.org/xmlns
     http://graphml.graphdrawing.org/xmlns/1.0/graphml.xsd">\n"#);

  out.push_str(r#" <key id="label" for="node" attr.name="label" attr.type="string">\n"#);
  out.push_str(r#" <key id="kind" for="node" attr.name="kind" attr.type="string">\n"#);
  out.push_str(r#" <key id="is_problematic" for="all" attr.name="is_problematic" attr.type="boolean">\n"#);
  out.push_str(r#"   <default>false</default>\n"#);
  out.push_str(r#" </key>\n"#);

  out.push_str(r#" <graph id="G" edgedefault="directed">\n"#);

  for (key, node) in g.nodes.iter() {
    out.push_str(&format!("    <node id=\"{}\">\n", key.as_str()));
    out.push_str(&format!("      <data key=\"label\">{}</data>\n", key.as_str()));
    out.push_str(&format!("      <data key=\"kind\">{}</data>\n", &node.kind));
    out.push_str(&format!("      <data key=\"is_problematic\">{}</data>\n", !node.problematic.is_empty()));
    out.push_str("    </node>\n");
  }

  for con in g.connections.values() {
    out.push_str(&format!("    <edge source=\"{}\" target=\"{}\">\n", con.from.as_str(), con.to.as_str()));
    out.push_str(&format!("      <data key=\"is_problematic\">{}</data>\n", !con.problematic.is_empty()));
    //match con.kind {
    //  ConnectionType::Composition => {
    //    out.push_str("arrowhead=diamond;");
    //  }
    //  ConnectionType::Usage => {
    //    out.push_str("style=dashed;");
    //  }
    //  ConnectionType::Inheritance => ()
    //}
    //out.push_str("]\n");
    out.push_str("    </edge>\n");
  }

  out.push_str("  </graph>\n</graphml>");
  out
}

fn visualize_graph_data(g: GraphData, vg: &mut VisualGraph) {
  let mut handles: BTreeMap<NodeId, NodeHandle> = BTreeMap::default();

  for (key, node) in g.nodes.iter() {
    let vis_name = format!("({}) {}", node.kind, node.name);
    let sz = Point::new(get_text_width(&vis_name), 100.);

    let handle = vg.add_node(Element::create(
      ShapeKind::new_box(&vis_name),
      get_style(!node.problematic.is_empty()),
      Orientation::LeftToRight,
      sz)
    );

    handles.insert(key.clone(), handle);
  }

  for con in g.connections.values() {
    let from = *handles.get(&con.from).unwrap();
    let to = *handles.get(&con.to).unwrap();
    vg.add_edge(
      Arrow{
        look: get_style(!con.problematic.is_empty()),
        ..Arrow::default()
      },
      from,
      to);
  }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct HierarchyNode {
  name: String,
  kind: String,
  value: usize,
  #[serde(skip_serializing_if = "Vec::is_empty")]
  children: Vec<HierarchyNode>,
  #[serde(skip_serializing_if = "Vec::is_empty")]
  connections: Vec<HierarchyConnection>,
}

#[derive(Debug, PartialEq, Serialize)]
struct HierarchyConnection {
  kind: String,
  to: Vec<String>,
  #[serde(skip_serializing_if = "Vec::is_empty")]
  problematic: Vec<String>,
}

impl HierarchyNode {
  pub fn new(name: impl Into<String>, kind: impl Into<String>, value: usize) -> Self {
    Self {
      name: name.into(),
      kind: kind.into(),
      value,
      children: vec![],
      connections: vec![],
    }
  }

  pub fn child(mut self, child: Self) -> Self {
    self.add_child(child);
    self
  }

  pub fn connection<I, S>(mut self, kind: impl Into<String>, to: I) -> Self
  where
    I: IntoIterator<Item = S>,
    S: Into<String>,
  {
    self.add_connection(kind, to);
    self
  }

  pub fn add_child(&mut self, child: Self) -> &mut Self {
    self.children.push(child);
    self
  }

  pub fn add_connection<I, S>(&mut self, kind: impl Into<String>, to: I) -> &mut Self
  where
    I: IntoIterator<Item = S>,
    S: Into<String>,
  {
    self.connections.push(HierarchyConnection {
      kind: kind.into(),
      to: to.into_iter().map(|part| part.into()).collect(),
      problematic: vec![],
    });
    self
  }

  pub fn merge(mut self, other: Self) -> Result<Self, String> {
    if self.name != other.name {
      return Err(format!("cannot merge nodes with different names: {} and {}", self.name, other.name));
    }

    self.connections.extend(other.connections);
    for other_child in other.children {
      if let Some(index) = self.children.iter().position(|child| child.name == other_child.name) {
        let child = self.children.remove(index);
        self.children.insert(index, child.merge(other_child)?);
      } else {
        self.children.push(other_child);
      }
    }
    Ok(self)
  }

  pub fn replace_connection_target(mut self, from: &[&str], to: &[&str]) -> Self {
    let from = from.iter().map(|part| (*part).to_owned()).collect::<Vec<_>>();
    let to = to.iter().map(|part| (*part).to_owned()).collect::<Vec<_>>();
    self.replace_connection_target_owned(&from, &to);
    self
  }

  fn replace_connection_target_owned(&mut self, from: &[String], to: &[String]) -> &mut Self {
    for connection in &mut self.connections {
      if connection.to == from {
        connection.to = to.to_vec();
      }
    }

    for child in &mut self.children {
      child.replace_connection_target_owned(from, to);
    }

    self
  }
}

#[derive(Debug, PartialEq)]
pub struct AstHierarchy {
  root: HierarchyNode,
  paths: BTreeMap<NodeId, Vec<String>>,
}

impl AstHierarchy {
  pub fn root(&self) -> &HierarchyNode {
    &self.root
  }

  pub fn path_for(&self, id: &NodeId) -> Option<&[String]> {
    self.paths.get(id).map(Vec::as_slice)
  }
}

#[derive(Debug, Default)]
struct DeclarationIndex {
  by_scope: BTreeMap<Vec<String>, BTreeMap<String, Vec<NodeId>>>,
  types_by_path: BTreeMap<Vec<String>, String>,
}

impl DeclarationIndex {
  fn insert(&mut self, scope: &[String], name: &str, id: NodeId) {
    self.by_scope
      .entry(scope.to_vec())
      .or_default()
      .entry(name.to_string())
      .or_default()
      .push(id);
  }

  fn lookup_in_scope(&self, scope: &[String], name: &str) -> &[NodeId] {
    self.by_scope
      .get(scope)
      .and_then(|symbols| symbols.get(name))
      .map(Vec::as_slice)
      .unwrap_or(&[])
  }

  fn resolve(&self, scope: &[String], name: &str) -> Option<NodeId> {
    let mut current_scope = scope;
    loop {
      let matches = self.lookup_in_scope(current_scope, name);
      if matches.len() == 1 {
        return Some(matches[0].clone());
      }
      if current_scope.is_empty() {
        return None;
      }
      current_scope = &current_scope[..current_scope.len() - 1];
    }
  }

  fn type_for_path(&self, path: &[String]) -> Option<&str> {
    self.types_by_path.get(path).map(String::as_str)
  }
}

fn build_declaration_index(ast: &[AST]) -> DeclarationIndex {
  let mut index = DeclarationIndex::default();
  for node in ast {
    index_declarations(node, &node.name, &[], &mut index);
  }
  // Type-based call resolution is a project-level operation. A standalone
  // file retains its syntactic receiver path because declarations may be
  // supplied by another translation unit or header.
  if ast.len() == 1 {
    index.types_by_path.clear();
  }
  index
}

fn index_declarations(node: &AST, file_path: &str, scope: &[String], index: &mut DeclarationIndex) {
  match &node.kind {
    Kind::File { .. } => {
      for child in &node.children {
        index_declarations(child, &node.name, scope, index);
      }
    }
    Kind::Class(_) | Kind::Function(_) | Kind::Variable(_) | Kind::Type => {
      let declaration_scope = declaration_scope(node, scope);
      let id = declaration_id(file_path, &declaration_scope, node);
      index.insert(&declaration_scope, &node.name, id);
      if let Some(type_name) = declaration_type_name(node) {
        let mut path = declaration_scope.clone();
        path.push(node.name.clone());
        index.types_by_path.entry(path).or_insert(type_name);
      }

      let mut child_scope = declaration_scope;
      child_scope.push(node.name.clone());
      for child in &node.children {
        index_declarations(child, file_path, &child_scope, index);
      }
    }
    _ => {}
  }
}

fn declaration_scope(node: &AST, scope: &[String]) -> Vec<String> {
  let mut declaration_scope = scope.to_vec();
  if let Kind::Function(function) = &node.kind {
    if let Some(class_name) = &function.in_external_namespace {
      declaration_scope.push(class_name.clone());
    }
  }
  declaration_scope
}

fn declaration_type_name(node: &AST) -> Option<String> {
  if !matches!(&node.kind, Kind::Variable(_)) {
    return None;
  }
  node.dependencies.iter().find_map(|dependency| {
    matches!(&dependency.kind, Kind::Reference(Reference::TypeRead))
      .then(|| dependency.name.clone())
  })
}

fn declaration_id(file_path: &str, scope: &[String], node: &AST) -> NodeId {
  let qualified_name = scope.iter()
    .chain(std::iter::once(&node.name))
    .cloned()
    .collect::<Vec<_>>()
    .join("::");
  NodeId::new(format!(
    "{file_path}::{qualified_name}:{}@{}..{}",
    declaration_kind(node),
    node.range.start,
    node.range.end,
  ))
}

fn declaration_kind(node: &AST) -> &'static str {
  match node.kind {
    Kind::Class(_) => "class",
    Kind::Function(_) => "function",
    Kind::Variable(_) => "variable",
    Kind::Type => "type",
    _ => unreachable!("declaration_kind called for a non-declaration"),
  }
}

fn external_node_id(name: &str) -> NodeId {
  NodeId::new(format!("external::{name}"))
}

pub fn ast_to_hierarchy(ast: &[AST]) -> AstHierarchy {
  let declarations = build_declaration_index(ast);
  let mut paths = BTreeMap::new();
  let root_path = ["Code".to_string()];
  let mut files: Vec<_> = ast.iter().filter_map(|node| {
    match &node.kind {
      Kind::File { .. } => Some(HierarchyNode::new(&node.name, "file", 1)),
      _ => None,
    }
  }).collect();

  let mut hierarchy_nodes = vec![];
  for node in ast {
    match &node.kind {
      Kind::File { .. } => {
        let mut file_children = hierarchy_file_children(node, &root_path, &declarations, &mut paths);
        for child in &mut file_children {
          child.add_connection("EncodedIn", [root_path[0].as_str(), node.name.as_str()]);
        }
        for child in file_children {
          merge_hierarchy_node(&mut hierarchy_nodes, child);
        }
      }
      _ => {
        if let Some(node) = hierarchy_node(node, &node.name, &[], &root_path, &declarations, &mut paths) {
          merge_hierarchy_node(&mut hierarchy_nodes, node);
        }
      }
    }
  }
  files.extend(hierarchy_nodes);

  AstHierarchy {
    root: HierarchyNode {
      name: "Code".to_string(),
      kind: "root".to_string(),
      value: 0,
      children: files,
      connections: vec![],
    },
    paths,
  }
}

fn merge_hierarchy_node(nodes: &mut Vec<HierarchyNode>, node: HierarchyNode) {
  if let Some(index) = nodes.iter().position(|existing| existing.name == node.name) {
    let existing = nodes.remove(index);
    nodes.insert(index, existing.merge(node).expect("nodes with the same name should merge"));
  } else {
    nodes.push(node);
  }
}

fn hierarchy_node(
  node: &AST,
  file_path: &str,
  scope: &[String],
  parent_path: &[String],
  declarations: &DeclarationIndex,
  paths: &mut BTreeMap<NodeId, Vec<String>>,
) -> Option<HierarchyNode> {
  match &node.kind {
    Kind::File { .. } => {
      let mut path = parent_path.to_vec();
      path.push(node.name.clone());
      let children = hierarchy_file_children(node, &path, declarations, paths);
      Some(HierarchyNode {
        name: node.name.clone(),
        kind: "file".to_string(),
        value: 0,
        children,
        connections: vec![],
      })
    }
    Kind::Class(_) | Kind::Function(_) | Kind::Variable(_) | Kind::Type => {
      let declaration_scope = declaration_scope(node, scope);
      let id = declaration_id(file_path, &declaration_scope, node);
      let mut path = parent_path.to_vec();
      path.push(node.name.clone());
      paths.insert(id, path.clone());
      let mut child_scope = declaration_scope;
      child_scope.push(node.name.clone());
      // References in a declaration's body can resolve its nested declarations,
      // such as function parameters and local variables.
      let connections = hierarchy_connections(node, &child_scope, declarations);
      let children = node.children.iter().filter_map(|child| {
        hierarchy_node(child, file_path, &child_scope, &path, declarations, paths)
      }).collect();
      Some(HierarchyNode {
        name: node.name.clone(),
        kind: declaration_kind(node).to_string(),
        value: 1,
        children,
        connections,
      })
    }
    _ => None,
  }
}

fn hierarchy_file_children(
  file: &AST,
  file_path: &[String],
  declarations: &DeclarationIndex,
  paths: &mut BTreeMap<NodeId, Vec<String>>,
) -> Vec<HierarchyNode> {
  let mut children = vec![];
  let mut external_classes = BTreeMap::new();

  for child in &file.children {
    let external_class = match &child.kind {
      Kind::Function(function) => function.in_external_namespace.as_ref(),
      _ => None,
    };

    if let Some(class_name) = external_class {
      let class_index = *external_classes.entry(class_name.clone()).or_insert_with(|| {
        let index = children.len();
        children.push(HierarchyNode {
          name: class_name.clone(),
          kind: "class".to_string(),
          value: 1,
          children: vec![],
          connections: vec![],
        });
        index
      });
      let mut class_path = file_path.to_vec();
      class_path.push(class_name.clone());
      if let Some(function) = hierarchy_node(child, &file.name, &[], &class_path, declarations, paths) {
        children[class_index].children.push(function);
      }
    } else if let Some(child) = hierarchy_node(child, &file.name, &[], file_path, declarations, paths) {
      children.push(child);
    }
  }

  children
}

fn hierarchy_connections(node: &AST, scope: &[String], declarations: &DeclarationIndex) -> Vec<HierarchyConnection> {
  let mut connections = vec![];
  match &node.kind {
    Kind::Function(_) => {
      collect_function_connections(&node.children, scope, declarations, &mut connections);
      collect_hierarchy_connections(&node.dependencies, scope, declarations, None, &mut connections);
    }
    Kind::Variable(_) if variable_initializer_has_call(node) => {
      for dependency in node.dependencies.iter().filter(|dependency| matches!(&dependency.kind, Kind::Reference(Reference::TypeRead))) {
        collect_hierarchy_connections(std::slice::from_ref(dependency), scope, declarations, None, &mut connections);
      }
    }
    _ => {
      collect_hierarchy_connections(&node.children, scope, declarations, None, &mut connections);
      collect_hierarchy_connections(&node.dependencies, scope, declarations, None, &mut connections);
    }
  }
  connections
}

fn collect_function_connections(
  nodes: &[AST],
  scope: &[String],
  declarations: &DeclarationIndex,
  connections: &mut Vec<HierarchyConnection>,
) {
  for node in nodes {
    if matches!(&node.kind, Kind::Variable(_)) && variable_initializer_has_call(node) {
      for dependency in node.dependencies.iter().filter(|dependency| !matches!(&dependency.kind, Kind::Reference(Reference::TypeRead))) {
        collect_hierarchy_connections(std::slice::from_ref(dependency), scope, declarations, None, connections);
      }
    } else {
      collect_hierarchy_connections(std::slice::from_ref(node), scope, declarations, None, connections);
    }
  }
}

fn variable_initializer_has_call(variable: &AST) -> bool {
  variable.dependencies.iter().any(ast_contains_call)
}

fn ast_contains_call(node: &AST) -> bool {
  matches!(&node.kind, Kind::Reference(Reference::Call))
    || node.children.iter().any(ast_contains_call)
    || node.dependencies.iter().any(ast_contains_call)
}

fn collect_hierarchy_connections(
  nodes: &[AST],
  scope: &[String],
  declarations: &DeclarationIndex,
  receiver: Option<&[String]>,
  connections: &mut Vec<HierarchyConnection>,
) {
  for node in nodes {
    match &node.kind {
      // A parameterized type is represented by an outer reference with its
      // base type and arguments in `dependencies`. Connections should target
      // those actual types, not the combined source spelling.
      Kind::Reference(Reference::TypeRead) if !node.dependencies.is_empty() => {
        collect_hierarchy_connections(&node.dependencies, scope, declarations, None, connections);
      }
      Kind::Reference(kind) => {
        let to = if matches!(kind, Reference::Call) {
          receiver.map(|path| {
            if let Some(type_name) = declarations.type_for_path(path) {
              vec![type_name.to_string(), node.name.clone()]
            } else {
              path.iter().cloned().chain(std::iter::once(node.name.clone())).collect()
            }
          }).unwrap_or_else(|| hierarchy_reference_path(scope, &node.name, declarations))
        } else {
          hierarchy_reference_path(scope, &node.name, declarations)
        };
        connections.push(HierarchyConnection {
          kind: format!("{kind:?}"),
          to: to.clone(),
          problematic: vec![],
        });
        collect_hierarchy_connections(&node.children, scope, declarations, Some(&to), connections);
        // Arguments are evaluated independently; they are not receivers of the call.
        collect_hierarchy_connections(&node.dependencies, scope, declarations, None, connections);
      }
      Kind::Class(_) | Kind::Function(_) | Kind::Variable(_) | Kind::Type => {},
      _ => {
        collect_hierarchy_connections(&node.children, scope, declarations, receiver, connections);
        collect_hierarchy_connections(&node.dependencies, scope, declarations, receiver, connections);
      }
    }
  }
}

fn hierarchy_reference_path(scope: &[String], name: &str, declarations: &DeclarationIndex) -> Vec<String> {
  let mut current_scope = scope;
  loop {
    if declarations.lookup_in_scope(current_scope, name).len() == 1 {
      return current_scope.iter().cloned().chain(std::iter::once(name.to_string())).collect();
    }
    if current_scope.is_empty() {
      break;
    }
    current_scope = &current_scope[..current_scope.len() - 1];
  }
  name.split("::").map(str::to_string).collect()
}

pub fn attach_graph_connections(mut hierarchy: AstHierarchy, graph: &GraphData) -> AstHierarchy {
  let missing_nodes: Vec<_> = graph.nodes.iter()
    .filter(|(id, _)| !hierarchy.paths.contains_key(*id))
    .map(|(id, entity)| (id.clone(), entity))
    .collect();
  if !missing_nodes.is_empty() {
    let external_index = hierarchy.root.children.iter()
      .position(|node| node.name == "External")
      .unwrap_or_else(|| {
        hierarchy.root.children.push(HierarchyNode {
          name: "External".to_string(),
          kind: "group".to_string(),
          value: 0,
          children: vec![],
          connections: vec![],
        });
        hierarchy.root.children.len() - 1
      });
    let external = &mut hierarchy.root.children[external_index];
    for (id, entity) in missing_nodes {
      let path = vec!["Code".to_string(), "External".to_string(), entity.name.clone()];
      external.children.push(HierarchyNode {
        name: entity.name.clone(),
        kind: entity.kind.clone(),
        value: 1,
        children: vec![],
        connections: vec![],
      });
      hierarchy.paths.insert(id, path);
    }
  }

  for connection in graph.connections.values() {
    let Some(source_path) = hierarchy.paths.get(&connection.from) else {
      continue;
    };
    let Some(target_path) = hierarchy.paths.get(&connection.to) else {
      continue;
    };
    if let Some(source) = hierarchy_node_at_path_mut(&mut hierarchy.root, &source_path[1..]) {
      source.connections.push(HierarchyConnection {
        kind: hierarchy_connection_kind(&connection.kind).to_string(),
        to: target_path.clone(),
        problematic: connection.problematic.clone(),
      });
    }
  }
  hierarchy
}

fn hierarchy_node_at_path_mut<'a>(node: &'a mut HierarchyNode, path: &[String]) -> Option<&'a mut HierarchyNode> {
  if path.is_empty() {
    return Some(node);
  }
  let child = node.children.iter_mut().find(|child| child.name == path[0])?;
  hierarchy_node_at_path_mut(child, &path[1..])
}

fn hierarchy_connection_kind(kind: &ConnectionType) -> &'static str {
  match kind {
    ConnectionType::Usage => "usage",
    ConnectionType::Inheritance => "inheritance",
    ConnectionType::Composition => "composition",
  }
}

pub fn ast_to_graph(ast: Vec<AST>, code: &str) -> GraphData {
  let declarations = build_declaration_index(&ast);
  let mut g = GraphData { nodes: BTreeMap::default(), connections: BTreeMap::default() };
  for node in ast.iter() {
    g = extract_node(node, code, g, &declarations, &node.name)
  }
  g
}

fn get_style(problematic: bool) -> StyleAttr {
  StyleAttr::new(
    if problematic {
      Color::fast("red")
    } else {
      Color::fast("black")
    },
    2,
    Some(Color::new(0xf2f2f2ff)), // gray95
    0,
    15
  )
}

fn extract_node(
  input: &AST,
  code: &str,
  base: GraphData,
  declarations: &DeclarationIndex,
  file_path: &str,
) -> GraphData {
  let mut base = base;
  match &input.kind {
    Kind::File { content } => {
      for child in input.children.iter() {
        base = extract_node(child, &content, base, declarations, &input.name)
      }
      base
    },
    Kind::Class(ref cl) => {
      let input_id = declaration_id(file_path, &[], input);
      base.nodes.insert(input_id.clone(), Entity {
        kind: if cl.is_abstract { "A".to_string() } else { "C".to_string() },
        name: input.name.clone(),
        problematic: is_problematic(input) } );
      for dependecy in input.dependencies.iter() {
        let dep_id = declarations.resolve(&[], &dependecy.name)
          .unwrap_or_else(|| external_node_id(&dependecy.name));
        if !base.nodes.contains_key(&dep_id) {
          base.nodes.insert(dep_id.clone(), Entity {
            kind: "Ref".to_string(),
            name: dependecy.name.clone(),
            problematic: is_problematic(dependecy),
          });
        }
        base.add_graph_connection(Connection {
          kind: ConnectionType::Inheritance,
          from: input_id.clone(),
          to: dep_id,
          problematic: vec![],
        });
      }
      for child in input.children.iter() {
        base = extract_references(child, &input_id, code, base, declarations);
      }
      base
    },
    Kind::Type|Kind::Variable(_) => {
      base.nodes.insert(declaration_id(file_path, &[], input), Entity {
        kind: get_entity_type(&input).to_string(),
        name: input.name.clone(),
        problematic: is_problematic(input)} );
      base
    },
    Kind::Function(fun) => {
      match fun.in_external_namespace {
        Some(ref class_name) => {
          let class_id = declarations.resolve(&[], class_name)
            .unwrap_or_else(|| external_node_id(class_name));
          if !base.nodes.contains_key(&class_id) {
            base.nodes.insert(class_id.clone(), Entity {
              kind: "C".to_string(),
              name: input.name.clone(),
              problematic: is_problematic(input)} );
          }
          base = extract_references(input, &class_id, code, base, declarations);
        }
        None => {
          let input_id = declaration_id(file_path, &[], input);
          base.nodes.insert(input_id.clone(), Entity {
            kind: "F".to_string(),
            name: input.name.clone(),
            problematic: is_problematic(input)} );
          base = extract_references(input, &input_id, code, base, declarations);
        }
      }
      base
    },
    Kind::Unhandled(_element) => base,
    _ => todo!()
  }
}

fn extract_references(
  input: &AST,
  from: &NodeId,
  code: &str,
  base: GraphData,
  declarations: &DeclarationIndex,
) -> GraphData {
  let mut base = base;
  match &input.kind {
    Kind::Reference(r) => {
      let dep_id = declarations.resolve(&[], &input.name)
        .unwrap_or_else(|| external_node_id(&input.name));
      if !base.nodes.contains_key(&dep_id) {
        base.nodes.insert(dep_id.clone(), Entity {
          kind: "Ref".to_string(),
          name: input.name.clone(),
          problematic: is_problematic(input),
        });
      }
      base.add_graph_connection(Connection {
        kind: match r {
          Reference::Read|Reference::Write|Reference::Call => ConnectionType::Usage,
          Reference::TypeRead => ConnectionType::Composition,
          r => todo!("{:?}", r),
        },
        from: from.clone(),
        to: dep_id,
        problematic: is_problematic(input),
      });
      base
    },
    Kind::Function(_) => {
      // Parameter declarations are part of a function's signature, not a
      // composition owned by its enclosing class. Their type references are
      // retained in the AST for hierarchy views but do not create graph edges.
      for child in input.children.iter() {
        if matches!(&child.kind, Kind::Variable(variable) if variable.visibility == "public") {
          continue;
        }
        base = extract_references(child, from, code, base, declarations);
      }
      base
    },
    Kind::Unhandled(_element) => base,
    Kind::Variable(_) => {
      for dependency in &input.dependencies {
        base = extract_references(dependency, from, code, base, declarations);
      }
      base
    }
    Kind::LintError(_) => base, // TODO change is_problematic
    Kind::Type => base,
    _ => todo!("{:?}", input.kind)
  }
}

/// Some nodes make the output only less readable. Keep them only when
/// they create problems in the code and need attention
pub fn remove_visual_noise(graph: GraphData) -> GraphData {
  let GraphData { nodes, connections } = graph;
  let mut nodes_to_be_removed: HashSet<_> = nodes.iter().filter_map(|(name, node)| match node.kind.as_str() {
    "T"|"V"|"F"|"Ref" => {
      if node.problematic.is_empty() {
        Some(name.clone())
      } else {
        None
      }
    }
    _ => None,
  }).collect();

  let connections = connections.into_iter().filter(|(_, con)| {
    if !con.problematic.is_empty() {
      nodes_to_be_removed.remove(&con.to);
      nodes_to_be_removed.remove(&con.from);
      true
    } else {
      !nodes_to_be_removed.contains(&con.to)
    }
  }).collect();

  let nodes = nodes.into_iter().filter(|(name, _node)| !nodes_to_be_removed.contains(name) ).collect();

  GraphData { nodes, connections }
}

fn get_entity_type(input: &AST) -> &str {
  match &input.kind {
    Kind::Class(ref cl) => if cl.is_abstract {
      "A"
    } else {
      "C"
    }
    Kind::Function(_fun) => "F",
    Kind::Type => "T",
    Kind::Variable(_var) => "V",
    Kind::Reference(_reftype) => "Ref",
    //Kind::Unhandled(_element) => (),
    _ => todo!()
  }
}

fn get_text_width(text: &str) -> f64 {
  (text.len() as f64 * 8.) + 20.
}

fn is_problematic(node: &AST) -> Vec<String> {
  node.children.iter().filter_map(|n| match &n.kind {
    Kind::LintError(err) => Some(format!("{err}")),
    //Kind::Unhandled(_) => true,
    _ => None,
  }).collect()
}

#[cfg(test)]
mod tests {
  use pretty_assertions::assert_eq;
  use super::*;

  #[test]
  fn html_export_loads_its_script_from_the_assets_folder() {
    let html = to_html(vec![], "");

    assert!(html.contains("<script src=\"assets/zoomable-circle-packing.js\"></script>"));
    assert!(html.contains("<script id=\"graph-data\" type=\"application/json\">{\"name\":\"Code\""));
    assert!(!html.contains("function graphmlFromHierarchy"));
  }

  #[test]
  fn hierarchy_node_builder_adds_children_and_connections() {
    let mut hierarchy = HierarchyNode::new("Task", "class", 1)
      .child(
        HierarchyNode::new("id", "variable", 1)
          .connection("TypeRead", ["int"]),
      )
      .connection("Depend", ["TaskRepository"]);
    hierarchy
      .add_child(HierarchyNode::new("title", "variable", 1))
      .add_connection("TypeRead", ["Task"]);

    assert_eq!(serde_json::to_value(hierarchy).unwrap(), serde_json::json!({
      "name": "Task",
      "kind": "class",
      "value": 1,
      "children": [
        {
          "name": "id",
          "kind": "variable",
          "value": 1,
          "connections": [{ "kind": "TypeRead", "to": ["int"] }],
        },
        { "name": "title", "kind": "variable", "value": 1 },
      ],
      "connections": [
        { "kind": "Depend", "to": ["TaskRepository"] },
        { "kind": "TypeRead", "to": ["Task"] },
      ],
    }));
  }

  #[test]
  fn hierarchy_node_merge_combines_connections_and_matching_children() {
    let task = HierarchyNode::new("Task", "class", 1)
      .connection("EncodedIn", ["Task.h"])
      .child(HierarchyNode::new("id", "variable", 1).connection("TypeRead", ["int"]))
      .merge(
        HierarchyNode::new("Task", "class", 1)
          .connection("EncodedIn", ["Task.cpp"])
          .child(HierarchyNode::new("id", "variable", 1).connection("Read", ["value"]))
          .child(HierarchyNode::new("title", "variable", 1)),
      ).unwrap();

    assert_eq!(serde_json::to_value(task).unwrap(), serde_json::json!({
      "name": "Task", "kind": "class", "value": 1,
      "connections": [
        { "kind": "EncodedIn", "to": ["Task.h"] },
        { "kind": "EncodedIn", "to": ["Task.cpp"] },
      ],
      "children": [
        {
          "name": "id", "kind": "variable", "value": 1,
          "connections": [
            { "kind": "TypeRead", "to": ["int"] },
            { "kind": "Read", "to": ["value"] },
          ],
        },
        { "name": "title", "kind": "variable", "value": 1 },
      ],
    }));
  }

  #[test]
  fn hierarchy_node_merge_rejects_different_names() {
    let task = HierarchyNode::new("Task", "class", 1);

    assert!(task.merge(HierarchyNode::new("Other", "class", 1)).is_err());
  }

  #[test]
  fn declaration_index_uses_source_location_to_distinguish_equal_names() {
    let function = AST {
      name: "helper".to_string(),
      kind: Kind::Function(crate::ast::Function {
        is_virtual: false,
        visibility: "public".to_string(),
        in_external_namespace: None,
      }),
      range: 10..20,
      ..AST::default()
    };
    let ast = vec![AST {
      name: "sample.cpp".to_string(),
      kind: Kind::File { content: String::new() },
      children: vec![
        function,
        AST {
          name: "helper".to_string(),
          kind: Kind::Function(crate::ast::Function {
            is_virtual: false,
            visibility: "public".to_string(),
            in_external_namespace: None,
          }),
          range: 30..40,
          ..AST::default()
        },
      ],
      ..AST::default()
    }];

    let index = build_declaration_index(&ast);
    let helpers = index.lookup_in_scope(&[], "helper");

    assert_eq!(helpers.len(), 2);
    assert_ne!(helpers[0], helpers[1]);
    assert_eq!(helpers[0].as_str(), "sample.cpp::helper:function@10..20");
    assert_eq!(helpers[1].as_str(), "sample.cpp::helper:function@30..40");
  }

  #[test]
  fn ast_hierarchy_records_paths_for_nested_declarations() {
    let ast = vec![AST {
      name: "sample.cpp".to_string(),
      kind: Kind::File { content: String::new() },
      children: vec![AST {
        name: "Widget".to_string(),
        kind: Kind::Class(crate::ast::Class { is_abstract: false }),
        range: 0..100,
        children: vec![AST {
          name: "run".to_string(),
          kind: Kind::Function(crate::ast::Function {
            is_virtual: false,
            visibility: "public".to_string(),
            in_external_namespace: None,
          }),
          range: 20..30,
          ..AST::default()
        }],
        ..AST::default()
      }],
      ..AST::default()
    }];

    let hierarchy = ast_to_hierarchy(&ast);

    assert_eq!(hierarchy.root.name, "Code");
    assert_eq!(hierarchy.root.children[0].name, "sample.cpp");
    assert_eq!(hierarchy.root.children[0].value, 1);
    assert!(hierarchy.root.children[0].children.is_empty());
    assert_eq!(hierarchy.root.children[1].name, "Widget");
    assert_eq!(hierarchy.root.children[1].connections, vec![HierarchyConnection {
      kind: "EncodedIn".to_string(),
      to: vec!["Code".to_string(), "sample.cpp".to_string()],
      problematic: vec![],
    }]);
    assert_eq!(
      hierarchy.paths[&NodeId::new("sample.cpp::Widget::run:function@20..30")],
      vec!["Code", "Widget", "run"],
    );
  }

  #[test]
  fn ast_hierarchy_merges_declarations_from_multiple_files() {
    let ast = vec![
      AST {
        name: "Widget.h".to_string(),
        kind: Kind::File { content: String::new() },
        children: vec![AST {
          name: "Widget".to_string(),
          kind: Kind::Class(crate::ast::Class { is_abstract: false }),
          range: 0..10,
          ..AST::default()
        }],
        ..AST::default()
      },
      AST {
        name: "Widget.cpp".to_string(),
        kind: Kind::File { content: String::new() },
        children: vec![AST {
          name: "Widget".to_string(),
          kind: Kind::Class(crate::ast::Class { is_abstract: false }),
          range: 0..10,
          ..AST::default()
        }],
        ..AST::default()
      },
    ];

    let hierarchy = ast_to_hierarchy(&ast);

    assert_eq!(hierarchy.root.children.len(), 3);
    assert_eq!(hierarchy.root.children[2].name, "Widget");
    assert_eq!(hierarchy.root.children[2].connections, vec![
      HierarchyConnection {
        kind: "EncodedIn".to_string(),
        to: vec!["Code".to_string(), "Widget.h".to_string()],
        problematic: vec![],
      },
      HierarchyConnection {
        kind: "EncodedIn".to_string(),
        to: vec!["Code".to_string(), "Widget.cpp".to_string()],
        problematic: vec![],
      },
    ]);
  }

  #[test]
  fn graph_connections_are_attached_using_hierarchy_paths() {
    let ast = vec![AST {
      name: "sample.cpp".to_string(),
      kind: Kind::File { content: String::new() },
      children: vec![
        AST {
          name: "Source".to_string(),
          kind: Kind::Class(crate::ast::Class { is_abstract: false }),
          range: 0..10,
          ..AST::default()
        },
        AST {
          name: "Target".to_string(),
          kind: Kind::Class(crate::ast::Class { is_abstract: false }),
          range: 20..30,
          ..AST::default()
        },
      ],
      ..AST::default()
    }];
    let source = NodeId::new("sample.cpp::Source:class@0..10");
    let target = NodeId::new("sample.cpp::Target:class@20..30");
    let graph = GraphData {
      nodes: BTreeMap::from([
        (source.clone(), Entity { kind: "C".to_string(), name: "Source".to_string(), problematic: vec![] }),
        (target.clone(), Entity { kind: "C".to_string(), name: "Target".to_string(), problematic: vec![] }),
      ]),
      connections: GraphData::from_connections(vec![Connection {
        kind: ConnectionType::Usage,
        from: source,
        to: target,
        problematic: vec!["problem".to_string()],
      }]),
    };

    let hierarchy = attach_graph_connections(ast_to_hierarchy(&ast), &graph);
    let source = &hierarchy.root.children[1];

    assert_eq!(source.connections, vec![
      HierarchyConnection {
        kind: "EncodedIn".to_string(),
        to: vec!["Code".to_string(), "sample.cpp".to_string()],
        problematic: vec![],
      },
      HierarchyConnection {
        kind: "usage".to_string(),
        to: vec!["Code".to_string(), "Target".to_string()],
        problematic: vec!["problem".to_string()],
      },
    ]);
  }

  #[test]
  fn non_problematic_variables_should_be_filtered() {
    let graph = GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyGlobalVar"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalVar".to_string(),
          problematic: vec!["Global variables create hidden dependencies".to_string()],
        }),
        (NodeId::new("MyGlobalConstant"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalConstant".to_string(),
          problematic: vec![],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyGlobalVar"),
          problematic: vec!["Global variables create hidden dependencies".to_string()],
        },
      ]),
    };
    assert_eq!(remove_visual_noise(graph), GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyGlobalVar"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalVar".to_string(),
          problematic: vec!["Global variables create hidden dependencies".to_string()],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyGlobalVar"),
          problematic: vec!["Global variables create hidden dependencies".to_string()],
        },
      ]),
    });
  }

  #[test]
  fn non_problematic_nodes_with_problematic_connections_should_stay() {
    let graph = GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyGlobalConstant"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalConstant".to_string(),
          problematic: vec![],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyGlobalConstant"),
          problematic: vec!["Something is wrong".to_string()],
        },
      ]),
    };
    assert_eq!(remove_visual_noise(graph), GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyGlobalConstant"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalConstant".to_string(),
          problematic: vec![],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyGlobalConstant"),
          problematic: vec!["Something is wrong".to_string()],
        },
      ]),
    });
  }

  #[test]
  fn remove_non_problematic_connections_to_uninteresting_nodes() {
    let graph = GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyGlobalConstant"), Entity {
          kind: "V".to_string(),
          name: "MyGlobalConstant".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyStruct"), Entity {
          kind: "T".to_string(),
          name: "MyStruct".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyExtStruct"), Entity {
          kind: "Ref".to_string(),
          name: "MyExtStruct".to_string(),
          problematic: vec![],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyGlobalConstant"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyClass"),
          to: NodeId::new("MyExtStruct"),
          problematic: vec![],
        },
        Connection {
          kind: ConnectionType::Usage,
          from: NodeId::new("MyGlobalConstant"),
          to: NodeId::new("MyStruct"),
          problematic: vec![],
        },
      ]),
    };
    assert_eq!(remove_visual_noise(graph), GraphData {
      nodes: BTreeMap::from([
        (NodeId::new("Interface"), Entity {
          kind: "I".to_string(),
          name: "Interface".to_string(),
          problematic: vec![],
        }),
        (NodeId::new("MyClass"), Entity {
          kind: "C".to_string(),
          name: "MyClass".to_string(),
          problematic: vec![],
        }),
      ]),
      connections: GraphData::from_connections(vec![
        Connection {
          kind: ConnectionType::Inheritance,
          from: NodeId::new("MyClass"),
          to: NodeId::new("Interface"),
          problematic: vec![],
        },
      ]),
    });
  }
}
