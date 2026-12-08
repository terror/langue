use super::*;

mod ambiguous_alternatives;
mod ambiguous_repetition;
mod annotation_placement;
mod capitalized_field;
mod duplicate_definition;
mod duplicate_entry;
mod duplicate_layout;
mod duplicate_operator;
mod empty_token;
mod eof_placement;
mod incomplete_layout;
mod inconsistent_label_fields;
mod invalid_annotation_arguments;
mod invalid_literal;
mod invalid_precedence;
mod lazy_repetition;
mod left_recursion;
mod member_without_members;
mod mixed_labels;
mod nested_field;
mod nullable_repetition;
mod placement_without_scope;
mod reserved_name;
mod shadowed_token;
mod token_order;
mod undefined_field;
mod undefined_kind;
mod undefined_mode;
mod undefined_name;
mod unknown_annotation;
mod unproductive_rule;
mod unqualified_member;
mod unresolved_import;
mod unused_rule;

#[derive(Clone, Copy, Debug, EnumIter, IntoStaticStr, PartialEq)]
#[strum(serialize_all = "snake_case")]
pub enum Lint {
  AmbiguousAlternatives,
  AmbiguousRepetition,
  AnnotationPlacement,
  CapitalizedField,
  DuplicateDefinition,
  DuplicateEntry,
  DuplicateLayout,
  DuplicateOperator,
  EmptyToken,
  EofPlacement,
  IncompleteLayout,
  InconsistentLabelFields,
  InvalidAnnotationArguments,
  InvalidLiteral,
  InvalidPrecedence,
  LazyRepetition,
  LeftRecursion,
  MemberWithoutMembers,
  MixedLabels,
  NestedField,
  NullableRepetition,
  PlacementWithoutScope,
  ReservedName,
  ShadowedToken,
  TokenOrder,
  UndefinedField,
  UndefinedKind,
  UndefinedMode,
  UndefinedName,
  UnknownAnnotation,
  UnproductiveRule,
  UnqualifiedMember,
  UnresolvedImport,
  UnusedRule,
}

impl Lint {
  #[must_use]
  pub fn code(self) -> &'static str {
    self.into()
  }

  pub(crate) fn run(self, context: &Context) -> Vec<Diagnostic> {
    match self {
      Self::AmbiguousAlternatives => ambiguous_alternatives::run(context),
      Self::AmbiguousRepetition => ambiguous_repetition::run(context),
      Self::AnnotationPlacement => annotation_placement::run(context),
      Self::CapitalizedField => capitalized_field::run(context),
      Self::DuplicateDefinition => duplicate_definition::run(context),
      Self::DuplicateEntry => duplicate_entry::run(context),
      Self::DuplicateLayout => duplicate_layout::run(context),
      Self::DuplicateOperator => duplicate_operator::run(context),
      Self::EmptyToken => empty_token::run(context),
      Self::EofPlacement => eof_placement::run(context),
      Self::IncompleteLayout => incomplete_layout::run(context),
      Self::InconsistentLabelFields => inconsistent_label_fields::run(context),
      Self::InvalidAnnotationArguments => {
        invalid_annotation_arguments::run(context)
      }
      Self::InvalidLiteral => invalid_literal::run(context),
      Self::InvalidPrecedence => invalid_precedence::run(context),
      Self::LazyRepetition => lazy_repetition::run(context),
      Self::LeftRecursion => left_recursion::run(context),
      Self::MemberWithoutMembers => member_without_members::run(context),
      Self::MixedLabels => mixed_labels::run(context),
      Self::NestedField => nested_field::run(context),
      Self::NullableRepetition => nullable_repetition::run(context),
      Self::PlacementWithoutScope => placement_without_scope::run(context),
      Self::ReservedName => reserved_name::run(context),
      Self::ShadowedToken => shadowed_token::run(context),
      Self::TokenOrder => token_order::run(context),
      Self::UndefinedField => undefined_field::run(context),
      Self::UndefinedKind => undefined_kind::run(context),
      Self::UndefinedMode => undefined_mode::run(context),
      Self::UndefinedName => undefined_name::run(context),
      Self::UnknownAnnotation => unknown_annotation::run(context),
      Self::UnproductiveRule => unproductive_rule::run(context),
      Self::UnqualifiedMember => unqualified_member::run(context),
      Self::UnresolvedImport => unresolved_import::run(context),
      Self::UnusedRule => unused_rule::run(context),
    }
  }

  #[must_use]
  pub fn severity(self) -> Severity {
    match self {
      Self::AmbiguousAlternatives
      | Self::AmbiguousRepetition
      | Self::AnnotationPlacement
      | Self::DuplicateDefinition
      | Self::DuplicateEntry
      | Self::DuplicateLayout
      | Self::DuplicateOperator
      | Self::EofPlacement
      | Self::IncompleteLayout
      | Self::InconsistentLabelFields
      | Self::InvalidAnnotationArguments
      | Self::InvalidLiteral
      | Self::InvalidPrecedence
      | Self::LeftRecursion
      | Self::NestedField
      | Self::NullableRepetition
      | Self::PlacementWithoutScope
      | Self::ReservedName
      | Self::UndefinedField
      | Self::UndefinedKind
      | Self::UndefinedMode
      | Self::UndefinedName
      | Self::UnknownAnnotation
      | Self::UnproductiveRule
      | Self::UnqualifiedMember
      | Self::UnresolvedImport => Severity::Error,
      Self::CapitalizedField
      | Self::EmptyToken
      | Self::LazyRepetition
      | Self::MemberWithoutMembers
      | Self::MixedLabels
      | Self::ShadowedToken
      | Self::TokenOrder
      | Self::UnusedRule => Severity::Warning,
    }
  }
}
