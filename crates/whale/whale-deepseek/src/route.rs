use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::{DIRECT_API_BASE_URL, DeepSeekModel};

/// Authorized ways Whale can reach DeepSeek inference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InferenceRoute {
    #[default]
    Direct,
    OpenCode,
    OpenRouter,
}

impl InferenceRoute {
    pub const ALL: [Self; 3] = [Self::Direct, Self::OpenCode, Self::OpenRouter];

    pub const fn base_url(self) -> &'static str {
        match self {
            Self::Direct => DIRECT_API_BASE_URL,
            Self::OpenCode => "https://opencode.ai/zen/v1",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
        }
    }

    pub const fn wire_model_id(self, model: DeepSeekModel) -> &'static str {
        match (self, model) {
            (Self::Direct | Self::OpenCode, model) => model.direct_api_id(),
            (Self::OpenRouter, DeepSeekModel::V4Pro) => "deepseek/deepseek-v4-pro",
            (Self::OpenRouter, DeepSeekModel::V4Flash) => "deepseek/deepseek-v4-flash",
        }
    }

    pub const fn capabilities(self) -> RouteCapabilities {
        match self {
            Self::Direct => RouteCapabilities {
                conformance_verified: true,
                preserves_reasoning_content: true,
                thinking_controls: true,
                // Strict schemas require DeepSeek's explicit beta endpoint;
                // the stable direct route must not overstate that guarantee.
                strict_tool_schemas: false,
                provider_provenance: true,
            },
            // Gateways are enabled only after their live conformance suite is
            // run for the selected model/version. Their entries exist now so
            // config and UI can model route identity without pretending parity.
            Self::OpenCode | Self::OpenRouter => RouteCapabilities {
                conformance_verified: false,
                preserves_reasoning_content: false,
                thinking_controls: false,
                strict_tool_schemas: false,
                provider_provenance: false,
            },
        }
    }
}

impl fmt::Display for InferenceRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Direct => "direct",
            Self::OpenCode => "opencode",
            Self::OpenRouter => "openrouter",
        })
    }
}

impl FromStr for InferenceRoute {
    type Err = RouteParseError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "direct" | "deepseek" => Ok(Self::Direct),
            "opencode" | "opencode-go" | "zen" => Ok(Self::OpenCode),
            "openrouter" => Ok(Self::OpenRouter),
            _ => Err(RouteParseError {
                rejected: value.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RouteCapabilities {
    pub conformance_verified: bool,
    pub preserves_reasoning_content: bool,
    pub thinking_controls: bool,
    pub strict_tool_schemas: bool,
    pub provider_provenance: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unsupported DeepSeek inference route `{rejected}`")]
pub struct RouteParseError {
    pub rejected: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_never_changes_the_model_family() {
        for route in InferenceRoute::ALL {
            for model in DeepSeekModel::ALL {
                assert!(route.wire_model_id(model).contains("deepseek"));
            }
        }
    }

    #[test]
    fn only_direct_starts_verified() {
        assert!(InferenceRoute::Direct.capabilities().conformance_verified);
        assert!(!InferenceRoute::OpenCode.capabilities().conformance_verified);
        assert!(
            !InferenceRoute::OpenRouter
                .capabilities()
                .conformance_verified
        );
    }
}
