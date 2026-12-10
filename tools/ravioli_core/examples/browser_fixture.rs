use ravioli_core::ast::{Class, Function, Kind, AST, Visibility};
use ravioli_core::visualize::VisualisationBuilder;

fn main() {
  let ast = vec![AST {
    name: "widget.cpp".into(),
    kind: Kind::File { content: String::new() },
    children: vec![AST {
      name: "Widget".into(),
      kind: Kind::Class(Class { is_abstract: false }),
      range: 0..100,
      children: vec![AST {
        name: "run".into(),
        kind: Kind::Function(Function {
          is_virtual: false,
          visibility: Visibility::Public,
          in_external_namespace: None,
        }),
        range: 20..30,
        ..AST::default()
      }],
      ..AST::default()
    }],
    ..AST::default()
  }];
  print!("{}", VisualisationBuilder::new().to_html(ast, ""));
}
