use super::*;

#[test]
fn lints() {
  Test::new()
    .args(["lints"])
    .stdout(indoc! {"
      ambiguous_alternatives       error
      ambiguous_repetition         error
      annotation_placement         error
      capitalized_field            warning
      duplicate_definition         error
      duplicate_entry              error
      duplicate_layout             error
      duplicate_operator           error
      empty_token                  warning
      eof_placement                error
      incomplete_layout            error
      inconsistent_label_fields    error
      invalid_annotation_arguments error
      invalid_literal              error
      invalid_precedence           error
      lazy_repetition              warning
      left_recursion               error
      member_without_members       warning
      mixed_labels                 warning
      nested_field                 error
      nullable_repetition          error
      placement_without_scope      error
      reserved_name                error
      shadowed_token               warning
      token_order                  warning
      undefined_field              error
      undefined_kind               error
      undefined_mode               error
      undefined_name               error
      unknown_annotation           error
      unproductive_rule            error
      unqualified_member           error
      unresolved_import            error
      unused_rule                  warning
    "})
    .success();
}
