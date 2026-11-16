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

pub fn expected_task_repository_header_hierarchy() -> HierarchyNode {
  node("TaskRepository", "class")
    .child(node("~TaskRepository", "function"))
    .child(node("add", "function")
      .connection("TypeRead", ["Task"])
      .child(node("title", "variable")
        .connection("TypeRead", ["std", "string"])))
    .child(node("all", "function")
      .connection("TypeRead", ["std", "vector"])
      .connection("TypeRead", ["Task"]))
    .child(node("complete", "function")
      .connection("TypeRead", ["bool"])
      .child(node("id", "variable")
        .connection("TypeRead", ["int"])))
}

pub fn expected_main_source_hierarchy() -> Vec<HierarchyNode> {
  vec![
    expected_main_source_global_var_hierarchy(),
    expected_main_source_main_function_hierarchy()
  ]
}

pub fn expected_main_source_global_var_hierarchy() -> HierarchyNode {
  node("task_storage", "variable")
    .connection("TypeRead", ["TaskStorage"])
}

pub fn expected_main_source_main_function_hierarchy() -> HierarchyNode {
  node("main", "function")
    .connection("Read", ["main", "argc"])
    .connection("Read", ["std", "cerr"])
    .connection("Read", ["main", "command"])
    .connection("Read", ["main", "argc"])
    .connection("Read", ["std", "cout"])
    .connection("Read", ["task_storage"])
    .connection("Call", ["task_storage", "add"])
    .connection("Call", ["task_storage", "add", "id"])
    .connection("Read", ["main", "argv"])
    .connection("Read", ["main", "command"])
    .connection("Read", ["task_storage"])
    .connection("Call", ["task_storage", "all"])
    .connection("Read", ["std", "cout"])
    .connection("Read", ["main", "task"])
    .connection("Call", ["main", "task", "id"])
    .connection("Read", ["main", "task"])
    .connection("Call", ["main", "task", "completed"])
    .connection("Read", ["main", "task"])
    .connection("Call", ["main", "task", "title"])
    .connection("Read", ["main", "command"])
    .connection("Read", ["main", "argc"])
    .connection("Read", ["task_storage"])
    .connection("Call", ["task_storage", "complete"])
    .connection("Call", ["std", "stoi"])
    .connection("Read", ["main", "argv"])
    .connection("Read", ["std", "cerr"])
    .connection("TypeRead", ["int"])
    .child(node("argc", "variable")
      .connection("TypeRead", ["int"]))
    .child(node("argv", "variable")
      .connection("TypeRead", ["char"]))
    .child(node("command", "variable")
      .connection("TypeRead", ["std", "string"])
      .connection("Read", ["main", "argv"]))
    .child(node("task", "variable")
      .connection("TypeRead", ["Task"]))
}

pub fn expected_task_storage_header_hierarchy() -> HierarchyNode {
  node("TaskStorage", "class")
    .connection("Depend", ["TaskRepository"])
    .child(node("add", "function")
      .connection("TypeRead", ["Task"])
      .child(node("title", "variable")
        .connection("TypeRead", ["std", "string"])))
    .child(node("all", "function")
      .connection("TypeRead", ["std", "vector"])
      .connection("TypeRead", ["Task"]))
    .child(node("complete", "function")
      .connection("TypeRead", ["bool"])
      .child(node("id", "variable")
        .connection("TypeRead", ["int"])))
    .child(node("tasks_", "variable")
      .connection("TypeRead", ["std", "vector"])
      .connection("TypeRead", ["Task"]))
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

