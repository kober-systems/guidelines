use std::path::Path;

use ravioli_core::visualize::HierarchyNode;

pub fn expected_task_header_hierarchy() -> HierarchyNode {
  node("Task", "class")
    .child(node("Task", "function")
      .connection("Write", ["Task", "id_"])
      .connection("Write", ["Task", "title_"])
      .child(node("id", "variable")
        .connection("TypeRead", ["int"]))
      .child(node("title", "variable")
        .connection("TypeRead", ["std", "string"])))
    .child(node("id", "function")
      .connection("Read", ["Task", "id_"])
      .connection("TypeRead", ["int"]))
    .child(node("title", "function")
      .connection("Read", ["Task", "title_"])
      .connection("TypeRead", ["std", "string"]))
    .child(node("completed", "function")
      .connection("Read", ["Task", "completed_"])
      .connection("TypeRead", ["bool"]))
    .child(node("complete", "function")
      .connection("Write", ["Task", "completed_"]))
    .child(node("id_", "variable")
      .connection("TypeRead", ["int"]))
    .child(node("title_", "variable")
      .connection("TypeRead", ["std", "string"]))
    .child(node("completed_", "variable")
      .connection("TypeRead", ["bool"]))
}

// Helper functions

fn node(name: &str, kind: &str) -> HierarchyNode {
  HierarchyNode::new(name, kind, 1)
}

fn hierarchy_file_name(fixture: &Path, relative_path: &str) -> String {
  fixture.join(relative_path).to_string_lossy().into_owned()
}

fn hierarchy_file(name: &str) -> HierarchyNode {
  HierarchyNode::new(name, "file", 0)
}

