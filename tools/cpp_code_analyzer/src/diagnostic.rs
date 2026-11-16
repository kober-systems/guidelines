use std::fmt::{self, Display};

use ravioli_core::ast::LintErrorTypes;

/// Diagnostics whose rules are specific to C++.
#[derive(Debug, PartialEq, Clone)]
pub enum CppLintErrorTypes {
  CppAbstractClassMissingDefaultDestructor(String),
  CppAbstractClassMethodNotVirtual(String, String),
  CppAbstractClassMethodMissingVirtualEnding(String, String),
  CppDerivedClassMethodIsVirtual(String, String),
  CppDerivedClassMethodHasVirtualEnding(String, String),
  CppDerivesAlwaysPublic(String),
  CppDerivesAlwaysFromAbstractInterfaces(String),
}

impl Display for CppLintErrorTypes {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    use CppLintErrorTypes::*;
    match self {
      CppAbstractClassMissingDefaultDestructor(class_name) => write!(f, "Abstract class '{class_name}' should provide a default destructor."),
      CppAbstractClassMethodNotVirtual(class_name, function_code) => write!(f, "method '{function_code}' in abstract class '{class_name}' must be virtual"),
      CppAbstractClassMethodMissingVirtualEnding(class_name, function_code) => write!(f, "Abstract class '{class_name}': missing `= 0;` for method '{function_code}'"),
      CppDerivedClassMethodIsVirtual(class_name, function_name) => write!(f, "Derived class `{class_name}` must not define virtual functions ('{function_name}')"),
      CppDerivedClassMethodHasVirtualEnding(class_name, function_name) => write!(f, "Derived class '{class_name}' method '{function_name}' should not be pure virtual"),
      CppDerivesAlwaysPublic(class_name) => write!(f, "Class '{class_name}': Derives must always be public"),
      CppDerivesAlwaysFromAbstractInterfaces(class_name) => write!(f, "Class '{class_name}': Derives must always be from abstract interfaces"),
    }
  }
}

impl From<CppLintErrorTypes> for LintErrorTypes {
  fn from(error: CppLintErrorTypes) -> Self {
    let code = match &error {
      CppLintErrorTypes::CppAbstractClassMissingDefaultDestructor(_) => "cpp.abstract_class_missing_default_destructor",
      CppLintErrorTypes::CppAbstractClassMethodNotVirtual(..) => "cpp.abstract_class_method_not_virtual",
      CppLintErrorTypes::CppAbstractClassMethodMissingVirtualEnding(..) => "cpp.abstract_class_method_missing_virtual_ending",
      CppLintErrorTypes::CppDerivedClassMethodIsVirtual(..) => "cpp.derived_class_method_is_virtual",
      CppLintErrorTypes::CppDerivedClassMethodHasVirtualEnding(..) => "cpp.derived_class_method_has_virtual_ending",
      CppLintErrorTypes::CppDerivesAlwaysPublic(_) => "cpp.derives_always_public",
      CppLintErrorTypes::CppDerivesAlwaysFromAbstractInterfaces(_) => "cpp.derives_always_from_abstract_interfaces",
    };
    LintErrorTypes::LanguageSpecific { code: code.to_string(), message: error.to_string() }
  }
}
