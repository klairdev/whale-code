use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// DeepSeek models supported by this Whale build.
///
/// This is an enum rather than a free-form string so a gateway can never
/// silently route Whale to another model family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DeepSeekModel {
    #[serde(rename = "deepseek-v4-pro")]
    V4Pro,
    #[serde(rename = "deepseek-v4-flash")]
    V4Flash,
}

impl DeepSeekModel {
    pub const ALL: [Self; 2] = [Self::V4Pro, Self::V4Flash];

    pub const fn direct_api_id(self) -> &'static str {
        match self {
            Self::V4Pro => "deepseek-v4-pro",
            Self::V4Flash => "deepseek-v4-flash",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::V4Pro => "DeepSeek V4 Pro",
            Self::V4Flash => "DeepSeek V4 Flash",
        }
    }

    pub const fn capabilities(self) -> ModelCapabilities {
        match self {
            Self::V4Pro => ModelCapabilities {
                context_window_tokens: 1_000_000,
                max_output_tokens: 384_000,
                supported_efforts: &[
                    ReasoningEffort::Low,
                    ReasoningEffort::High,
                    ReasoningEffort::Max,
                ],
                thinking: true,
                tool_calls: true,
                strict_tool_schemas: false,
                streaming: true,
            },
            Self::V4Flash => ModelCapabilities {
                context_window_tokens: 1_000_000,
                max_output_tokens: 384_000,
                supported_efforts: &[
                    ReasoningEffort::Low,
                    ReasoningEffort::High,
                    ReasoningEffort::Max,
                ],
                thinking: true,
                tool_calls: true,
                strict_tool_schemas: false,
                streaming: true,
            },
        }
    }
}

impl fmt::Display for DeepSeekModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.direct_api_id())
    }
}

impl FromStr for DeepSeekModel {
    type Err = ModelParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "deepseek-v4-pro" => Ok(Self::V4Pro),
            "deepseek-v4-flash" => Ok(Self::V4Flash),
            rejected => Err(ModelParseError {
                rejected: rejected.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unsupported model `{rejected}`; Whale accepts only its explicit DeepSeek model allowlist")]
pub struct ModelParseError {
    pub rejected: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelCapabilities {
    pub context_window_tokens: u64,
    pub max_output_tokens: u32,
    pub supported_efforts: &'static [ReasoningEffort],
    pub thinking: bool,
    pub tool_calls: bool,
    pub strict_tool_schemas: bool,
    pub streaming: bool,
}

impl ModelCapabilities {
    pub fn supports_effort(self, effort: ReasoningEffort) -> bool {
        self.supported_efforts.contains(&effort)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThinkingMode {
    #[default]
    Enabled,
    Disabled,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReasoningEffort {
    Low,
    #[default]
    High,
    Max,
}

impl fmt::Display for ReasoningEffort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Low => "low",
            Self::High => "high",
            Self::Max => "max",
        };
        f.write_str(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_explicit_deepseek_ids() {
        for model in DeepSeekModel::ALL {
            assert_eq!(model.to_string().parse(), Ok(model));
        }

        for rejected in [
            "deepseek-chat",
            "deepseek-reasoner",
            "openai/gpt-5",
            "anthropic/claude",
            "openrouter/auto",
            "deepseek-v4-pro:free",
        ] {
            assert!(rejected.parse::<DeepSeekModel>().is_err(), "{rejected}");
        }
    }

    #[test]
    fn capabilities_are_conservative_and_explicit() {
        let pro = DeepSeekModel::V4Pro.capabilities();
        assert!(pro.supports_effort(ReasoningEffort::Max));
        assert_eq!(pro.max_output_tokens, 384_000);

        let flash = DeepSeekModel::V4Flash.capabilities();
        assert_eq!(
            flash.supported_efforts,
            &[
                ReasoningEffort::Low,
                ReasoningEffort::High,
                ReasoningEffort::Max
            ]
        );
        assert_eq!(flash.context_window_tokens, 1_000_000);
    }
}
