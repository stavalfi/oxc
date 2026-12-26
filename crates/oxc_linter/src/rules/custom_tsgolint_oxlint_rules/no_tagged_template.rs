use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct NoTaggedTemplate;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows tagged template expressions. `String.raw` is left to
    /// `no-string-raw`.
    ///
    /// ### Why is this bad?
    ///
    /// A tag is a function call hidden in template syntax.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// sql`select ${value}`;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// sql.join([sql.raw("select "), sql.val(value)], sql.raw(""));
    /// ```
    NoTaggedTemplate(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Disallow tagged template expressions.",
);

impl Rule for NoTaggedTemplate {}
