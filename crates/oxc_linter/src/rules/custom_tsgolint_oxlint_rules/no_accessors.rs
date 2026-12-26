use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct NoAccessors;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows `get` and `set` accessor declarations in classes and object
    /// literals, and `accessor` fields.
    ///
    /// ### Why is this bad?
    ///
    /// A property read or write that runs code looks exactly like a plain field
    /// access, so a static reader cannot tell which reads call a function.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// class A {
    ///   get value(): number { return 1; }
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// class A {
    ///   value(): number { return 1; }
    /// }
    /// ```
    NoAccessors(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Disallow `get`/`set` accessors and `accessor` fields.",
);

impl Rule for NoAccessors {}
