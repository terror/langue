use super::*;

macro_rules! define_lint {
  (
    $name:ident {
      severity: $severity:ident
      $(,)?
    }
  ) => {
    struct $name;

    impl Lint for $name {
      fn code(&self) -> &'static str {
        module_path!().rsplit("::").next().unwrap()
      }

      fn run(&self, context: &Context) -> Vec<Diagnostic> {
        Self::run(context)
      }

      fn severity(&self) -> Severity {
        Severity::$severity
      }
    }

    inventory::submit!(&$name as &dyn Lint);
  };
}

inventory::collect!(&'static dyn Lint);

mod ambiguous_alternatives;
mod ambiguous_repetition;
mod annotation_placement;
mod capitalized_field;
mod duplicate_definition;
mod duplicate_entry;
mod duplicate_operator;
mod empty_token;
mod eof_placement;
mod inconsistent_label_fields;
mod invalid_annotation_arguments;
mod invalid_literal;
mod invalid_precedence;
mod lazy_repetition;
mod left_recursion;
mod member_without_members;
mod nested_field;
mod nullable_repetition;
mod placement_without_scope;
mod reserved_name;
mod shadowed_token;
mod token_order;
mod undefined_kind;
mod undefined_mode;
mod undefined_name;
mod unknown_annotation;
mod unproductive_rule;
mod unqualified_member;
mod unused_rule;

pub(crate) trait Lint: Sync {
  fn code(&self) -> &'static str;

  fn run(&self, context: &Context) -> Vec<Diagnostic>;

  fn severity(&self) -> Severity;
}
