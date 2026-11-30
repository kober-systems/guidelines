use cpp_code_analyzer::parser::parse_cpp_chunc;
use pretty_assertions::assert_eq;
use ravioli_core::visualize;
use serde_json::json;

#[path = "fixtures/enum_return_ast.rs"]
mod enum_return_ast;
#[path = "fixtures/enum_return_hierarchy.rs"]
mod enum_return_hierarchy;

#[test]
fn parses_enum_variants_as_children_of_the_enum_type() {
  let actual = parse_cpp_chunc("enum_return.cpp", enum_return_ast::SOURCE);

  assert_eq!(actual, enum_return_ast::expected_ast("enum_return.cpp"));
}

#[test]
fn nests_enum_variants_under_the_enum_in_the_hierarchy() {
  let actual = serde_json::to_value(
    visualize::ast_to_hierarchy(&[parse_cpp_chunc("enum_return.cpp", enum_return_ast::SOURCE)]).root(),
  ).unwrap();
  let mut children = enum_return_hierarchy::expected_hierarchy();
  for child in &mut children {
    child.add_connection("EncodedIn", ["Code", "enum_return.cpp"]);
  }

  assert_eq!(actual, json!({
    "name": "Code",
    "kind": "root",
    "value": 0,
    "children": [
      { "name": "enum_return.cpp", "kind": "file", "value": 1 },
      children[0],
      children[1],
    ],
  }));
}
