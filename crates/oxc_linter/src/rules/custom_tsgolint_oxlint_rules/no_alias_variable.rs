use oxc_macros::declare_oxc_lint;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::rule::{DefaultRuleConfig, Rule};

#[derive(Debug, Default, Clone, Deserialize)]
pub struct NoAliasVariable(Box<NoAliasVariableConfig>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BannedFunction {
    /// Name of the method whose result must not be saved in a variable.
    pub name: String,
    /// Package that declares the method.
    pub package: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct NoAliasVariableConfig {
    /// Methods that are safe to call again, so their result must not be saved in a variable.
    pub ban_functions: Vec<BannedFunction>,
}

declare_oxc_lint!(
    /// ### What it does
    ///
    /// Disallows a `const` that is only another name for a property path, or for the result of a configured method.
    ///
    /// ### Why is this bad?
    ///
    /// Splitting the source into aliases blocks code analysis tools from understanding exactly what the code does with the source.
    ///
    /// ### Examples
    ///
    /// Examples of **incorrect** code for this rule:
    /// ```ts
    /// const checker = this.#program.checker;
    /// checker.getTypeAtLocation(node);
    /// ```
    ///
    /// Examples of **correct** code for this rule:
    /// ```ts
    /// this.#program.checker.getTypeAtLocation(node);
    /// ```
    NoAliasVariable(tsgolint),
    custom_tsgolint_oxlint_rules,
    restriction,
    config = NoAliasVariableConfig,
    version = "1.86.0",
    short_description = "Disallow variables that are only another name for an existing value.",
);

impl Rule for NoAliasVariable {
    fn from_configuration(value: serde_json::Value) -> Result<Self, serde_json::error::Error> {
        DefaultRuleConfig::<Self>::from_value(value).map(DefaultRuleConfig::into_inner)
    }

    fn to_configuration(&self) -> Option<Result<serde_json::Value, serde_json::Error>> {
        Some(serde_json::to_value(&*self.0))
    }
}
