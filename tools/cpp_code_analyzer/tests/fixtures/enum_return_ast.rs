use cpp_code_analyzer::ast::{AST, Class, Function, Kind, Reference, Variable, Visibility};

pub const SOURCE: &str = include_str!("enum_return.cpp");

pub fn expected_ast(name: &str) -> AST {
  AST {
    name: name.to_string(),
    kind: Kind::File { content: SOURCE.to_string() },
    children: vec![
      AST {
        name: "Result".to_string(),
        kind: Kind::Type,
        children: vec![
          enum_variant("Success", 20..27),
          enum_variant("Failure", 29..36),
        ],
        range: 0..38,
        ..AST::default()
      },
      AST {
        name: "Processor".to_string(),
        kind: Kind::Class(Class { is_abstract: false }),
        children: vec![AST {
          name: "process".to_string(),
          kind: Kind::Function(Function {
            is_virtual: false,
            visibility: Visibility::Public,
            in_external_namespace: None,
          }),
          dependencies: vec![AST {
            name: "Result".to_string(),
            kind: Kind::Reference(Reference::TypeRead),
            range: 69..75,
            ..AST::default()
          }],
          range: 69..86,
          ..AST::default()
        }],
        range: 41..88,
        ..AST::default()
      },
    ],
    range: 0..90,
    ..AST::default()
  }
}

fn enum_variant(name: &str, range: core::ops::Range<usize>) -> AST {
  AST {
    name: name.to_string(),
    kind: Kind::Variable(Variable {
      is_const: true,
      visibility: Visibility::Public,
    }),
    range,
    ..AST::default()
  }
}
