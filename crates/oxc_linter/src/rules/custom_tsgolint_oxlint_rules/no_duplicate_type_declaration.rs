use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct NoDuplicateTypeDeclaration;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports a named type (an interface, or a type alias of an object,
    /// intersection or mapped type) whose structure equals another named type
    /// declared earlier in the program, and names the first declaration.
    ///
    /// ### Why is this bad?
    ///
    /// The same shape written twice drifts apart: one copy gains a field and the
    /// other does not.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// interface User { name: string; age: number }
    /// type Person = { age: number; name: string };
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// interface User { name: string; age: number }
    /// type Person = User;
    /// ```
    NoDuplicateTypeDeclaration(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Disallow named types that repeat the structure of another named type.",
);

impl Rule for NoDuplicateTypeDeclaration {}
