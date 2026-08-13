//! DeepSeek-native protocol policy for Whale Code.
//!
//! Whale deliberately supports one model family. Routes are interchangeable
//! ways to reach DeepSeek inference; they are not an escape hatch to arbitrary
//! models. This crate owns that invariant and the DeepSeek-specific controls
//! that a generic chat-completions abstraction would otherwise erase.

mod model;
mod policy;
mod route;

pub use model::{DeepSeekModel, ModelCapabilities, ModelParseError, ReasoningEffort, ThinkingMode};
pub use policy::{PolicyError, RequestPolicy, ThinkingConfig, ValidatedRequestPolicy};
pub use route::{InferenceRoute, RouteCapabilities, RouteParseError};

/// Stable direct API root. Callers append the selected API resource.
pub const DIRECT_API_BASE_URL: &str = "https://api.deepseek.com";

/// Beta direct API root used only for explicitly selected beta capabilities,
/// such as server-validated strict tool schemas.
pub const DIRECT_BETA_API_BASE_URL: &str = "https://api.deepseek.com/beta";
