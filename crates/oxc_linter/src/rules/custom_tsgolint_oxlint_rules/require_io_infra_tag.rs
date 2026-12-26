use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct RequireIoInfraTag;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// A function or method that calls a function it receives as a parameter
    /// (or as a function-typed property of an object parameter), directly or by
    /// passing it on, must carry `/** @io-infra <mode> */`, where `<mode>` is
    /// `sync`, `async` or `sync,async` by whether the called functions return a
    /// thenable. A wrong mode is fixed automatically.
    ///
    /// ### Why is this bad?
    ///
    /// Without the tag a static reader cannot tell which functions run code
    /// their callers hand them.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// export async function run({ fn }: { fn: () => Promise<void> }): Promise<void> {
    ///   await fn();
    /// }
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// /** @io-infra async */
    /// export async function run({ fn }: { fn: () => Promise<void> }): Promise<void> {
    ///   await fn();
    /// }
    /// ```
    RequireIoInfraTag(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Require `@io-infra <mode>` on functions that call a function parameter.",
);

impl Rule for RequireIoInfraTag {}
