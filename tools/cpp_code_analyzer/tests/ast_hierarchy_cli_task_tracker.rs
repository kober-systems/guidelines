use std::path::PathBuf;

use pretty_assertions::assert_eq;
use ravioli_core::visualize::{self, HierarchyNode};
use serde_json::{json, Value};

#[path = "fixtures/cli_task_tracker_ast.rs"]
mod cli_task_tracker_ast;
use cli_task_tracker_ast::*;

#[path = "fixtures/cli_task_tracker_hierarchy.rs"]
mod cli_task_tracker_hierarchy;
use cli_task_tracker_hierarchy::*;

#[test]
fn builds_hierarchy_for_task_header() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[include_task_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("include/Task.h").to_string_lossy(), vec![expected_task_header_hierarchy()]);
}

#[test]
fn builds_hierarchy_for_task_repository_header() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[include_task_repository_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("include/TaskRepository.h").to_string_lossy(), vec![expected_task_repository_header_hierarchy()]);
}

#[test]
fn builds_hierarchy_for_task_storage_test_main() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[test_task_storage_main_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("test/test_task_storage/test_main.cpp").to_string_lossy(), expected_task_storage_test_main_hierarchy());
}

#[test]
fn builds_hierarchy_for_main_source() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[main_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("src/main.cpp").to_string_lossy(), expected_main_source_hierarchy());
}

#[test]
fn builds_hierarchy_for_task_storage_header() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[task_storage_header_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("lib/TaskStorage/include/TaskStorage.h").to_string_lossy(), vec![expected_task_storage_header_hierarchy()]);
}

#[test]
fn builds_hierarchy_for_task_storage_source() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&[task_storage_source_ast(&fixture)]).root()).unwrap();

  assert_hierarchy(actual, &fixture.join("lib/TaskStorage/src/TaskStorage.cpp").to_string_lossy(), expected_task_storage_source_hierarchy());
}

#[test]
fn builds_hierarchy_for_whole_task_tracker_project() {
  let fixture = fixture();
  let actual = serde_json::to_value(visualize::ast_to_hierarchy(&all_asts(&fixture)).root()).unwrap();

  assert_eq!(actual, serde_json::to_value(expected_project_hierarchy(&fixture)).unwrap());
}

fn fixture() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cli_task_tracker")
}

fn assert_hierarchy(actual: Value, file: &str, mut children: Vec<HierarchyNode>) {
  for child in &mut children {
    child.add_connection("EncodedIn", ["Code", file]);
  }
  let mut expected_children = vec![json!({
    "name": file,
    "kind": "file",
    "value": 1,
  })];
  expected_children.extend(serde_json::to_value(children).unwrap().as_array().unwrap().clone());

  assert_eq!(actual, json!({
    "name": "Code",
    "kind": "root",
    "value": 0,
    "children": expected_children,
  }));
}

