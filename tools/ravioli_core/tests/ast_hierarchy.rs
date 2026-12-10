use ravioli_core::ast::{AST, Class, Function, Kind, Reference, Variable, Visibility};
use ravioli_core::visualize::{ast_to_hierarchy, NodeId};
use serde_json::json;
use pretty_assertions::assert_eq;

fn file(name: &str, children: Vec<AST>) -> AST {
  AST {
    name: name.to_string(),
    kind: Kind::File { content: String::new() },
    children,
    ..AST::default()
  }
}

#[test]
fn builds_a_declaration_hierarchy_and_omits_non_declarations() {
  let hierarchy = ast_to_hierarchy(&[file("widget.cpp", vec![
    AST {
      name: "Widget".to_string(),
      kind: Kind::Class(Class { is_abstract: false }),
      range: 0..100,
      children: vec![
        AST {
          name: "count".to_string(),
          kind: Kind::Variable(Variable { is_const: false, visibility: Visibility::Private }),
          range: 10..20,
          ..AST::default()
        },
        AST {
          name: "run".to_string(),
          kind: Kind::Function(Function {
            is_virtual: false,
            visibility: Visibility::Public,
            in_external_namespace: None,
          }),
          range: 30..40,
          children: vec![
            AST {
              name: "count".to_string(),
              kind: Kind::Variable(Variable { is_const: false, visibility: Visibility::Private }),
              range: 32..33,
              ..AST::default()
            },
          ],
          ..AST::default()
        },
        AST {
          name: "Widget".to_string(),
          kind: Kind::Reference(Reference::TypeRead),
          ..AST::default()
        },
      ],
      ..AST::default()
    },
  ])]);

  assert_eq!(
    serde_json::to_value(hierarchy.root()).unwrap(),
    json!({
      "name": "Code",
      "kind": "root",
      "value": 0,
      "children": [
        {
          "name": "widget.cpp",
          "kind": "file",
          "value": 0,
        },
        {
          "name": "Widget",
          "kind": "class",
          "value": 1,
          "children": [
            {"name": "count", "kind": "variable", "value": 1 },
            {"name": "run", "kind": "function", "value": 1, "children": [
                {"name": "count", "kind": "variable", "value": 1 }
              ],
            }
          ],
          "connections": [
            { "kind": "TypeRead", "to": ["Widget"] },
            { "kind": "EncodedIn", "to": ["widget.cpp"] }
          ]
        }
      ]
    }),
  );
}

#[test]
fn records_paths_using_file_scope_and_source_ranges() {
  let hierarchy = ast_to_hierarchy(&[file("widget.cpp", vec![AST {
    name: "Widget".to_string(),
    kind: Kind::Class(Class { is_abstract: false }),
    range: 0..100,
    children: vec![AST {
      name: "run".to_string(),
      kind: Kind::Function(Function {
        is_virtual: false,
        visibility: Visibility::Public,
        in_external_namespace: None,
      }),
      range: 30..40,
      ..AST::default()
    }],
    ..AST::default()
  }])]);

  assert_eq!(
    hierarchy.path_for(&NodeId::new("widget.cpp::Widget::run:function@30..40")),
    Some(vec![
      "Code".to_string(),
      "Widget".to_string(),
      "run".to_string(),
    ].as_slice()),
  );
}
