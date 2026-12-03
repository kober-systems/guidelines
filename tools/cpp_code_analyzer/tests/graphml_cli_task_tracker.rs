use std::{fs, path::PathBuf};

use pretty_assertions::assert_eq;
use ravioli_core::visualize;

#[path = "fixtures/cli_task_tracker_ast.rs"]
mod cli_task_tracker_ast;

#[test]
fn exports_cli_task_tracker_ast_as_graphml() {
  let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
  let project = fixtures.join("cli_task_tracker");
  let ast = cli_task_tracker_ast::all_asts(&project);

  let vis = visualize::VisualisationBuilder::new()
    .checker(cpp_code_analyzer::checker::add_cpp_lint_errors);
  let actual = vis.to_graphml(ast, "")
    .replace(project.to_string_lossy().as_ref(), "$FIXTURE");
  let expected = fs::read_to_string(fixtures.join("cli_task_tracker.graphml"))
    .expect("read GraphML fixture");

  assert_eq!(actual, expected);
}

#[test]
fn exports_full_cli_task_tracker_ast_as_graphml() {
  let fixtures = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
  let project = fixtures.join("cli_task_tracker");
  let ast = cli_task_tracker_ast::all_asts(&project);

  let vis = visualize::VisualisationBuilder::new()
    .checker(cpp_code_analyzer::checker::add_cpp_lint_errors)
    .full_references(true);
  let actual = vis.to_graphml(ast, "")
    .replace(project.to_string_lossy().as_ref(), "$FIXTURE");
  let expected = fs::read_to_string(fixtures.join("cli_task_tracker_full.graphml"))
    .expect("read full GraphML fixture");

  assert_eq!(actual, expected);
}
