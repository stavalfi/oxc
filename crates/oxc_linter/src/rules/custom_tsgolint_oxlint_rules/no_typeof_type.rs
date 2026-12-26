use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct NoTypeofType;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows `typeof X` in a type position (a type query), everywhere:
    /// aliases, type arguments, tuples, unions and property types.
    ///
    /// ### Why is this bad?
    ///
    /// A type derived from a value has no name of its own, so the same shape
    /// ends up spelled in several places instead of being declared once.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// type User = z.infer<typeof USER_SCHEMA>;
    /// type Made = ReturnType<typeof make>;
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// interface User { name: string }
    /// const USER_SCHEMA: z.ZodType<User> = z.object({ name: z.string() });
    /// const isText = typeof value === "string";
    /// ```
    NoTypeofType(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Disallow `typeof X` in type positions.",
);

impl Rule for NoTypeofType {}
