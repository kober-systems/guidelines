use ravioli_core::ast::{Kind, LintError, AST};
use crate::diagnostic::CppLintErrorTypes;

/// Run the shared checks together with the C++-specific checks.
pub fn check_global_codechunk(ast: Vec<AST>) -> Vec<LintError> {
  ravioli_core::checker::check_global_codechunk_with_policy(ast, has_entrypoint, add_cpp_diagnostics)
}

/// Add shared and C++ diagnostics using the C++ entry-point policy.
pub fn add_lint_errors(ast: Vec<AST>) -> Vec<AST> {
  add_cpp_diagnostics(ravioli_core::checker::add_lint_errors_with_policy(ast, has_entrypoint))
}

fn has_entrypoint(input: &AST) -> bool {
  let mut has_setup = false;
  let mut has_loop = false;
  for node in &input.children {
    if let Kind::Function(_) = node.kind {
      match node.name.trim() {
        "main" => return true,
        "setup" => { if has_loop { return true; } has_setup = true; },
        "loop" => { if has_setup { return true; } has_loop = true; },
        _ => (),
      }
    }
  }
  false
}

/// Add shared and C++ diagnostics, including the C++ entry-point policy.
pub fn add_cpp_lint_errors(ast: Vec<AST>) -> Vec<AST> {
  add_lint_errors(ast)
}

fn add_cpp_diagnostics(mut ast: Vec<AST>) -> Vec<AST> {
  for file in &mut ast {
    if let Kind::File { content } = &file.kind {
      for node in &mut file.children {
        if let Kind::Class(class) = &node.kind {
          let mut errors = Vec::new();
          for child in &node.children {
            if let Kind::Function(fun) = &child.kind {
              if class.is_abstract {
                let function_code = &content[child.range.clone()];
                if !fun.is_virtual {
                  if !function_code.starts_with("virtual") {
                    errors.push((CppLintErrorTypes::CppAbstractClassMethodNotVirtual(node.name.clone(), function_code.to_string()), child.range.clone()));
                  }
                  if !function_code.replace(" ", "").ends_with("=0;") {
                    errors.push((CppLintErrorTypes::CppAbstractClassMethodMissingVirtualEnding(node.name.clone(), function_code.to_string()), child.range.clone()));
                  }
                }
              } else if !fun.is_virtual {
                if child.name.starts_with("virtual") {
                  errors.push((CppLintErrorTypes::CppDerivedClassMethodIsVirtual(node.name.clone(), child.name.clone()), child.range.clone()));
                }
                if child.name.replace(" ", "").ends_with("=0;") {
                  errors.push((CppLintErrorTypes::CppDerivedClassMethodHasVirtualEnding(node.name.clone(), child.name.clone()), child.range.clone()));
                }
              }
            }
          }
          node.children.extend(errors.into_iter().map(|(kind, range)| AST {
            kind: Kind::LintError(kind.into()), range, ..AST::default()
          }));
          if class.is_abstract && !node.children.iter().any(|child| {
            matches!(&child.kind, Kind::Function(fun) if fun.is_virtual && child.name == format!("~{}", node.name))
          }) {
            node.children.push(AST {
              kind: Kind::LintError(CppLintErrorTypes::CppAbstractClassMissingDefaultDestructor(node.name.clone()).into()),
              range: node.range.clone(),
              ..AST::default()
            });
          }
          for dependency in &node.dependencies {
            if !dependency.name.starts_with("Abstract") {
              node.children.push(AST {
                kind: Kind::LintError(CppLintErrorTypes::CppDerivesAlwaysFromAbstractInterfaces(node.name.clone()).into()),
                range: node.range.clone(),
                ..AST::default()
              });
            }
          }
        }
      }
    }
  }
  ast
}
