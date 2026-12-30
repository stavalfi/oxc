use oxc_macros::declare_oxc_lint;

use crate::rule::Rule;

#[derive(Debug, Default, Clone)]
pub struct RequireRedisAbortSignal;

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Requires every redis command to run on a client that
    /// `.withAbortSignal(signal)` returned.
    ///
    /// ### Why is this bad?
    ///
    /// A redis command without an abort signal cannot be cancelled, so a caller
    /// that aborts still waits for the command.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// await client.get("key");
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// await client.withAbortSignal(signal).get("key");
    ///
    /// const bound = client.withAbortSignal(signal);
    /// await bound.get("key");
    /// ```
    RequireRedisAbortSignal(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    version = "1.86.0",
    short_description = "Require `.withAbortSignal(...)` on every redis command.",
);

impl Rule for RequireRedisAbortSignal {}
