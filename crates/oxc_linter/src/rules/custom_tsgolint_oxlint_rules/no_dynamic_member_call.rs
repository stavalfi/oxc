use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct NoDynamicMemberCall;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Reports a call or `new` whose callee chain contains an element access
    /// whose key type is not a single string, number or unique symbol literal.
    ///
    /// ### Why is this bad?
    ///
    /// `a[b].c()` with `b: string` can call any member, so the call cannot be
    /// resolved to one declaration.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// declare const b: string;
    /// a[b].c();
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// a["k"].c();
    /// resource[Symbol.asyncDispose]();
    /// ```
    NoDynamicMemberCall(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Disallow calls through a computed member whose key is not a single literal.",
);

impl Rule for NoDynamicMemberCall {}
