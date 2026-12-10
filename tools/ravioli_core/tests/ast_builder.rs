use ravioli_core::ast::{Kind, LintInstruction, Reference, AST};

#[test]
fn builds_ast_with_chained_children_dependencies_range_and_instructions() {
  let ast = AST::new("example", Kind::Namespace)
    .child(AST::new("first", Kind::Type))
    .child(AST::new("second", Kind::Type))
    .dependency(AST::new("target", Kind::Reference(Reference::Read)))
    .range(2..12)
    .instruction(LintInstruction { ident: "ignore".into(), reason: "example".into() });

  assert_eq!(ast.name, "example");
  assert_eq!(ast.kind, Kind::Namespace);
  assert_eq!(ast.children.iter().map(|node| node.name.as_str()).collect::<Vec<_>>(), ["first", "second"]);
  assert_eq!(ast.dependencies[0].name, "target");
  assert_eq!(ast.range, 2..12);
  assert_eq!(ast.instructions, vec![LintInstruction { ident: "ignore".into(), reason: "example".into() }]);
  assert_eq!(ast.children[0].range, 0..0);
  assert!(ast.children[0].dependencies.is_empty());
  assert!(ast.children[0].instructions.is_empty());
}
