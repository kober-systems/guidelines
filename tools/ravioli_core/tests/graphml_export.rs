use ravioli_core::ast::{AST, Class, Kind, Function, Visibility};
use ravioli_core::visualize::{VisualisationBuilder};

#[test]
fn html_uses_graphml_geometry() {
  let ast = || vec![AST {
    name: "widget.cpp".into(),
    kind: Kind::File { content: String::new() },
    children: vec![AST {
      name: "Widget".into(),
      kind: Kind::Class(Class { is_abstract: false }),
      ..AST::default()
    }],
    ..AST::default()
  }];
  let graphml = to_graphml(ast());
  let html = VisualisationBuilder::new().to_html(ast(), "");
  let json = html.split("<script id=\"graph-data\" type=\"application/json\">").nth(1).unwrap()
    .split("</script>").next().unwrap();
  let data: serde_json::Value = serde_json::from_str(json).unwrap();
  for node in data["nodes"].as_array().unwrap().iter().filter(|node| node["path"].as_array().unwrap().len() > 1) {
    let label = node["name"].as_str().unwrap();
    let before = graphml.split(&format!("<y:NodeLabel>{label}</y:NodeLabel>")).next().unwrap();
    let geometry = before.rsplit("<y:Geometry ").next().unwrap();
    for field in ["x", "y", "width", "height"] {
      let expected: u64 = geometry.split(&format!("{field}=\"")).nth(1).unwrap().split('"').next().unwrap().parse().unwrap();
      assert_eq!(node[field].as_u64(), Some(expected), "{label} {field}");
    }
  }
  assert!(!html.contains("id=\"export-graphml\""));
  assert!(!html.contains("src=\"zoomable-circle-packing.js\""));
  assert!(html.contains("const graphData = document.getElementById(\"graph-data\")"));
  assert!(html.contains("marker-end"));
  assert!(html.contains("connection-highlight"));
  assert!(html.contains("node-highlight"));
  assert!(html.contains("edge.kind"));
  assert!(html.contains("id=\"connection-filters\""));
  assert!(html.contains("input.checked = true"));
  assert!(html.contains("updateConnectionVisibility"));
  assert!(html.contains("id=\"impact-depth\"><option value=\"all\">All</option><option value=\"1\" selected>1</option>"));
  assert!(html.contains("highlightImpact"));
  assert!(html.contains("impactDepth.value"));
  assert!(html.contains("id=\"child-depth\"><option value=\"all\" selected>All</option><option value=\"0\">0</option>"));
  assert!(html.contains("childDepth.value"));
  assert!(html.contains("id=\"impact-direction\"><option value=\"using\" selected>using</option><option value=\"used-by\">used by</option>"));
  assert!(html.contains("impactDirection.value"));
  assert!(html.contains("wheel.diagram"));
  assert!(html.contains("pointerdown.diagram"));
  assert!(html.contains("zoom-selection"));
}

#[test]
fn graphml_exports_hierarchy_and_problem_metadata() {
  let ast = vec![AST {
    name: "widget.cpp".into(),
    kind: Kind::File { content: String::new() },
    children: vec![AST {
      name: "Widget".into(),
      kind: Kind::Class(Class { is_abstract: false }),
      range: 0..10,
      ..AST::default()
    }],
    ..AST::default()
  }];

  let graphml = to_graphml(ast);
  assert!(graphml.contains("<node id=\"Code::widget.cpp\""));
  assert!(graphml.contains("<node id=\"Code::Widget\""));
  assert!(graphml.contains("source=\"Code::Widget\""));
  assert!(graphml.contains("target=\"Code::widget.cpp\""));
  assert!(graphml.contains("<data key=\"path\">Code / widget.cpp</data>"));
  assert!(graphml.contains("<data key=\"path\">Code / Widget</data>"));
  assert!(graphml.contains("<data key=\"kind\">EncodedIn</data>"));
  assert!(graphml.contains("<key id=\"d1\" for=\"edge\" yfiles.type=\"edgegraphics\"/>"));
  assert!(graphml.contains("<y:EdgeLabel>EncodedIn</y:EdgeLabel>"));
  assert!(graphml.contains("<y:Arrows source=\"none\" target=\"standard\"/>"));
  assert!(graphml.contains("attr.name=\"is_problematic\""));
  assert!(graphml.contains("attr.name=\"problematic\""));
  assert!(graphml.contains("edgedefault=\"directed\""));
  assert!(graphml.contains("<y:NodeLabel>widget.cpp</y:NodeLabel>"));
  assert!(graphml.contains("<y:NodeLabel>Widget</y:NodeLabel>"));
  let x_for = |name: &str| -> usize {
    let label = format!("<y:NodeLabel>{name}</y:NodeLabel>");
    graphml.split(&label).next().unwrap().rsplit("<y:Geometry ").next().unwrap()
      .split("x=\"").nth(1).unwrap().split('"').next().unwrap().parse().unwrap()
  };
  assert!(x_for("Widget") < x_for("widget.cpp"));
}

#[test]
fn graphml_places_independent_nodes_at_distinct_positions() {
  let ast = vec!["one.cpp", "two.cpp"].into_iter().map(|name| AST {
    name: name.into(),
    kind: Kind::File { content: String::new() },
    ..AST::default()
  }).collect();
  let graphml = to_graphml(ast);
  assert!(graphml.contains("<y:Geometry x=\"0\" y=\"0\""));
  assert!(!graphml.contains("<y:Geometry x=\"0\" y=\"0\" width=\"60\" height=\"40\"/><y:NodeLabel>two.cpp"));
}

#[test]
fn nested_declaration_problem_messages_are_preserved_and_escaped() {
  let ast = vec![AST {
    name: "widget.cpp".into(),
    kind: Kind::File { content: String::new() },
    children: vec![AST {
      name: "run".into(),
      kind: Kind::Function(Function { is_virtual: false, visibility: Visibility::Public, in_external_namespace: None }),
      children: vec![AST {
        kind: Kind::Unhandled("bad <name> & value".into()),
        ..AST::default()
      }],
      ..AST::default()
    }],
    ..AST::default()
  }];
  let graphml = to_graphml(ast);
  assert!(graphml.contains("bad &lt;name&gt; &amp; value"));
}

fn to_graphml(ast: Vec<AST>) -> String {
  VisualisationBuilder::new().to_graphml(ast, "")
}
