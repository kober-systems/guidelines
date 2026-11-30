use ravioli_core::visualize::HierarchyNode;

pub fn expected_hierarchy() -> Vec<HierarchyNode> {
  vec![
    HierarchyNode::new("Result", "type", 1)
      .child(HierarchyNode::new("Success", "variable", 1))
      .child(HierarchyNode::new("Failure", "variable", 1)),
    HierarchyNode::new("Processor", "class", 1)
      .child(HierarchyNode::new("process", "function", 1)
        .connection("TypeRead", ["Result"])),
  ]
}
