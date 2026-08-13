use serde::{Deserialize, Serialize};

use crate::{DeepSeekModel, ReasoningEffort, ThinkingMode};

/// DeepSeek's explicit `thinking` request object.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThinkingConfig {
    #[serde(rename = "type")]
    pub mode: ThinkingMode,
}

impl From<ThinkingMode> for ThinkingConfig {
    fn from(mode: ThinkingMode) -> Self {
        Self { mode }
    }
}

/// User intent before model capability validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestPolicy {
    pub thinking: ThinkingMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<ReasoningEffort>,
}

impl Default for RequestPolicy {
    fn default() -> Self {
        Self {
            thinking: ThinkingMode::Enabled,
            reasoning_effort: Some(ReasoningEffort::High),
        }
    }
}

impl RequestPolicy {
    pub fn validate(self, model: DeepSeekModel) -> Result<ValidatedRequestPolicy, PolicyError> {
        let capabilities = model.capabilities();
        if self.thinking == ThinkingMode::Enabled && !capabilities.thinking {
            return Err(PolicyError::ThinkingUnsupported { model });
        }

        if self.thinking == ThinkingMode::Disabled && self.reasoning_effort.is_some() {
            return Err(PolicyError::EffortWithoutThinking);
        }

        if let Some(effort) = self.reasoning_effort
            && !capabilities.supports_effort(effort)
        {
            return Err(PolicyError::EffortUnsupported { model, effort });
        }

        Ok(ValidatedRequestPolicy {
            thinking: self.thinking.into(),
            reasoning_effort: self.reasoning_effort,
        })
    }
}

/// Policy safe to serialize onto a DeepSeek request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ValidatedRequestPolicy {
    pub thinking: ThinkingConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reasoning_effort: Option<ReasoningEffort>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    #[error("{model} does not support thinking mode")]
    ThinkingUnsupported { model: DeepSeekModel },
    #[error("reasoning effort cannot be set while thinking is disabled")]
    EffortWithoutThinking,
    #[error("{model} does not natively support reasoning effort `{effort}`")]
    EffortUnsupported {
        model: DeepSeekModel,
        effort: ReasoningEffort,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_the_deepseek_wire_shape() {
        let validated = RequestPolicy::default()
            .validate(DeepSeekModel::V4Flash)
            .unwrap();
        let json = serde_json::to_value(validated).unwrap();
        assert_eq!(json["thinking"]["type"], "enabled");
        assert_eq!(json["reasoning_effort"], "high");
    }

    #[test]
    fn disabled_thinking_omits_effort() {
        let validated = RequestPolicy {
            thinking: ThinkingMode::Disabled,
            reasoning_effort: None,
        }
        .validate(DeepSeekModel::V4Pro)
        .unwrap();
        let json = serde_json::to_value(validated).unwrap();
        assert_eq!(json["thinking"]["type"], "disabled");
        assert!(json.get("reasoning_effort").is_none());
    }

    #[test]
    fn rejects_silent_effort_coercion() {
        // Whale's low/medium/high/leviathan settings control orchestration.
        // The native V4 wire remains restricted to DeepSeek's documented
        // low/high/max values, so no compatibility coercion can happen here.
        for model in DeepSeekModel::ALL {
            assert!(model.capabilities().supports_effort(ReasoningEffort::Low));
            assert!(model.capabilities().supports_effort(ReasoningEffort::High));
            assert!(model.capabilities().supports_effort(ReasoningEffort::Max));
        }
    }
}
