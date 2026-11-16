use std::collections::{BTreeMap, BTreeSet};
use super::*;

struct Node<'a> {
  data: &'a HierarchyNode,
  path: Vec<String>,
  parent: Option<usize>,
  children: Vec<usize>,
}

fn collect<'a>(data: &'a HierarchyNode, parent: Option<usize>, path: Vec<String>, nodes: &mut Vec<Node<'a>>) -> usize {
  let mut path = path;
  path.push(data.name.clone());
  let id = nodes.len();
  nodes.push(Node { data, path: path.clone(), parent, children: vec![] });
  for child in &data.children {
    let child_id = collect(child, Some(id), path.clone(), nodes);
    nodes[id].children.push(child_id);
  }
  id
}

fn child(nodes: &[Node<'_>], id: usize, name: &str) -> Option<usize> {
  let mut matches = nodes[id].children.iter().copied().filter(|&i| nodes[i].data.name == name);
  let result = matches.next()?;
  if matches.next().is_some() { None } else { Some(result) }
}

fn ancestor(nodes: &[Node<'_>], mut id: usize, kind: &str) -> Option<usize> {
  loop {
    if nodes[id].data.kind == kind { return Some(id); }
    id = nodes[id].parent?;
  }
}

fn resolve(nodes: &[Node<'_>], source: usize, path: &[String], depth: usize) -> Option<usize> {
  if depth > nodes.len() || path.is_empty() { return None; }
  let name = &path[0];
  let function = ancestor(nodes, source, "function");
  let class = ancestor(nodes, source, "class");
  let mut current = function.and_then(|id| child(nodes, id, name))
    .or_else(|| class.filter(|&id| nodes[id].data.name == *name))
    .or_else(|| class.and_then(|id| child(nodes, id, name)))
    .or_else(|| child(nodes, 0, name))?;
  for (index, name) in path.iter().enumerate().skip(1) {
    let direct = child(nodes, current, name);
    let mut candidates = BTreeSet::new();
    for connection in &nodes[current].data.connections {
      if connection.kind == "TypeRead" {
        if let Some(ty) = resolve(nodes, current, &connection.to, depth + 1) {
          if let Some(member) = child(nodes, ty, name) { candidates.insert(member); }
        }
      }
    }
    let next = direct.or_else(|| if candidates.len() == 1 { candidates.iter().next().copied() } else { None });
    if let Some(next) = next { current = next; }
    else if index == path.len() - 1 { return None; }
  }
  Some(current)
}

fn xml(value: &str) -> String {
  value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

fn path_id(path: &[String]) -> String {
  let components: Vec<String> = path.iter().map(|component| {
    let mut encoded = String::new();
    for ch in component.chars() {
      if ch.is_whitespace() || ch == ':' || ch == '%' {
        for byte in ch.to_string().bytes() { encoded.push_str(&format!("%{byte:02X}")); }
      } else {
        encoded.push(ch);
      }
    }
    encoded
  }).collect();
  xml(&components.join("::"))
}

fn data(key: &str, value: &str) -> String {
  format!("<data key=\"{key}\">{}</data>\n", xml(value))
}

fn problems(out: &mut String, messages: &[String]) {
  out.push_str(&data("is_problematic", if messages.is_empty() { "false" } else { "true" }));
  out.push_str(&data("problematic", &serde_json::to_string(messages).expect("messages serialize")));
}

fn node_graphics(out: &mut String, name: &str, group: bool, geometry: super::graphml_layout::Geometry) {
  let label = xml(name);
  let super::graphml_layout::Geometry { x, y, width, height } = geometry;
  if group {
    out.push_str(&format!("<data key=\"d0\"><y:ProxyAutoBoundsNode><y:Realizers active=\"0\"><y:GroupNode><y:Geometry x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\"/><y:NodeLabel>{label}</y:NodeLabel><y:Shape type=\"roundrectangle\"/><y:State closed=\"false\"/></y:GroupNode></y:Realizers></y:ProxyAutoBoundsNode></data>\n"));
  } else {
    out.push_str(&format!("<data key=\"d0\"><y:ShapeNode><y:Geometry x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\"/><y:NodeLabel>{label}</y:NodeLabel><y:Shape type=\"ellipse\"/></y:ShapeNode></data>\n"));
  }
}

fn node_xml(id: usize, nodes: &[Node<'_>], node_problems: &BTreeMap<Vec<String>, Vec<String>>, geometry: &[super::graphml_layout::Geometry], out: &mut String) {
  let node = &nodes[id];
  let group = !node.children.is_empty();
  out.push_str(&format!("<node id=\"{}\"{}>\n", path_id(&node.path), if group { " yfiles.foldertype=\"group\"" } else { "" }));
  out.push_str(&data("path", &node.path.join(" / ")));
  out.push_str(&data("kind", &node.data.kind));
  problems(out, node_problems.get(&node.path).map(Vec::as_slice).unwrap_or(&[]));
  node_graphics(out, &node.data.name, group, geometry[id]);
  if group {
    out.push_str(&format!("<graph id=\"g{id}\" edgedefault=\"directed\">\n"));
    for &child in &node.children { node_xml(child, nodes, node_problems, geometry, out); }
    out.push_str("</graph>\n");
  }
  out.push_str("</node>\n");
}

type Edge = (usize, usize, String, bool, Vec<String>);

struct Prepared<'a> {
  nodes: Vec<Node<'a>>,
  ids: BTreeMap<Vec<String>, usize>,
  external: BTreeMap<Vec<String>, usize>,
  edges: Vec<Edge>,
  geometry: Vec<super::graphml_layout::Geometry>,
}

fn prepare(hierarchy: &AstHierarchy) -> Prepared<'_> {
  let mut nodes = vec![];
  collect(&hierarchy.root, None, vec![], &mut nodes);
  let mut ids: BTreeMap<Vec<String>, usize> = nodes.iter().enumerate().skip(1).map(|(i, n)| (n.path.clone(), i)).collect();
  let mut external = BTreeMap::new();
  let mut edges = vec![];
  for source in 1..nodes.len() {
    for connection in &nodes[source].data.connections {
      let target = resolve(&nodes, source, &connection.to, 0);
      let path = target.map(|id| nodes[id].path.clone()).unwrap_or_else(|| connection.to.clone());
      let kind = if connection.kind == "Read" && target.map(|id| nodes[id].data.kind.as_str()) == Some("function") { "Call" } else { &connection.kind };
      if !ids.contains_key(&path) {
        let id = ids.len() + 1;
        ids.insert(path.clone(), id);
        external.insert(path.clone(), id);
      }
      edges.push((source, ids[&path], kind.to_string(), target.is_some(), connection.problematic.clone()));
    }
  }
  let mut parents: Vec<_> = nodes.iter().map(|node| node.parent).collect();
  let max_id = external.values().copied().max().unwrap_or(nodes.len() - 1);
  parents.resize(max_id + 1, Some(0));
  let dependencies: Vec<_> = edges.iter()
    .map(|(source, target, kind, _, _)| (*source, *target, kind == "TypeRead" || kind == "Call")).collect();
  let geometry = super::graphml_layout::calculate_prioritized(&parents, &dependencies);
  Prepared { nodes, ids, external, edges, geometry }
}

pub(super) fn html_data(hierarchy: &AstHierarchy) -> serde_json::Value {
  let prepared = prepare(hierarchy);
  let mut nodes: Vec<_> = prepared.nodes.iter().enumerate().map(|(id, node)| {
    let g = prepared.geometry[id];
    serde_json::json!({"path": node.path, "name": node.data.name, "kind": node.data.kind,
      "parent": node.parent, "x": g.x, "y": g.y, "width": g.width, "height": g.height})
  }).collect();
  for (path, id) in &prepared.external {
    let g = prepared.geometry[*id];
    nodes.push(serde_json::json!({"path": path, "name": path.last().map(String::as_str).unwrap_or("External"),
      "kind": "external", "parent": 0, "x": g.x, "y": g.y, "width": g.width, "height": g.height, "id": id}));
  }
  // External IDs are assigned in discovery order, not path order.
  let mut indexed = vec![serde_json::Value::Null; prepared.geometry.len()];
  for (id, node) in nodes.drain(..).enumerate() {
    let index = node.get("id").and_then(|v| v.as_u64()).map(|v| v as usize).unwrap_or(id);
    indexed[index] = node;
  }
  let edges: Vec<_> = prepared.edges.iter().map(|(source, target, kind, _, problematic)|
    serde_json::json!({"source": source, "target": target, "kind": kind, "problematic": problematic})).collect();
  serde_json::json!({"nodes": indexed, "edges": edges})
}

pub(super) fn export(ast: Vec<AST>, code: &str, full: bool) -> String {
  let ast = if full { ast } else { crate::checker::filter_references_in_scope(ast) };
  let ast = crate::checker::add_lint_errors(ast);
  let hierarchy = ast_to_hierarchy(&ast);
  let graph = remove_visual_noise(ast_to_graph(ast, code));
  let mut node_problems: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
  let hierarchy = attach_graph_connections(hierarchy, &graph);
  for (id, entity) in &graph.nodes {
    if let Some(path) = hierarchy.paths.get(id) {
      let messages = node_problems.entry(path.to_vec()).or_default();
      for message in &entity.problematic {
        if !messages.contains(message) { messages.push(message.clone()); }
      }
    }
  }
  let Prepared { nodes, ids, external, edges, geometry } = prepare(&hierarchy);
  let max_id = geometry.len() - 1;
  let mut path_ids = vec![String::new(); max_id + 1];
  for (path, id) in &ids { path_ids[*id] = path_id(path); }
  let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\" xmlns:y=\"http://www.yworks.com/xml/graphml\">\n<key id=\"d0\" for=\"node\" yfiles.type=\"nodegraphics\"/>\n<key id=\"d1\" for=\"edge\" yfiles.type=\"edgegraphics\"/>\n<key id=\"path\" for=\"node\" attr.name=\"path\" attr.type=\"string\"/>\n<key id=\"kind\" for=\"all\" attr.name=\"kind\" attr.type=\"string\"/>\n<key id=\"is_problematic\" for=\"all\" attr.name=\"is_problematic\" attr.type=\"boolean\"/>\n<key id=\"problematic\" for=\"all\" attr.name=\"problematic\" attr.type=\"string\"/>\n<graph id=\"G\" edgedefault=\"directed\">\n");
  for &id in &nodes[0].children { node_xml(id, &nodes, &node_problems, &geometry, &mut out); }
  for (path, id) in external {
    out.push_str(&format!("<node id=\"{}\">\n", path_ids[id]));
    out.push_str(&data("path", &path.join(" / ")));
    out.push_str(&data("kind", "external"));
    problems(&mut out, &[]);
    node_graphics(&mut out, path.last().map(String::as_str).unwrap_or("External"), false, geometry[id]);
    out.push_str("</node>\n");
  }
  let mut seen = BTreeSet::new();
  for (source, target, kind, resolved, messages) in edges {
    if resolved && matches!(kind.as_str(), "Read" | "Write" | "Call") && !seen.insert((source, target, kind.clone())) { continue; }
    out.push_str(&format!("<edge source=\"{}\" target=\"{}\">\n", path_ids[source], path_ids[target]));
    out.push_str(&data("kind", &kind));
    out.push_str(&format!("<data key=\"d1\"><y:PolyLineEdge><y:Path sx=\"0.0\" sy=\"0.0\" tx=\"0.0\" ty=\"0.0\"/><y:LineStyle color=\"#999999\" type=\"line\" width=\"1.0\"/><y:Arrows source=\"none\" target=\"standard\"/><y:EdgeLabel>{}</y:EdgeLabel><y:BendStyle smoothed=\"false\"/></y:PolyLineEdge></data>\n", xml(&kind)));
    problems(&mut out, &messages);
    out.push_str("</edge>\n");
  }
  out.push_str("</graph>\n</graphml>\n");
  out
}
