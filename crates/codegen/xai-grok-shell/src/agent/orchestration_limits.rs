//! Live, per-session Whale orchestration limits.
//!
//! The coordinator's construction-time values are immutable ceilings. These
//! overrides only narrow those ceilings when `/effort` or an embedded mission
//! selects a smaller topology in an already-running TUI session.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

use xai_grok_tools::implementations::grok_build::task::coordinator::{
    SessionSubagentLimitProvider, SessionSubagentLimits,
};

fn limits() -> &'static RwLock<HashMap<String, SessionSubagentLimits>> {
    static LIMITS: OnceLock<RwLock<HashMap<String, SessionSubagentLimits>>> = OnceLock::new();
    LIMITS.get_or_init(|| RwLock::new(HashMap::new()))
}

/// Narrow the subagent budget for one active parent session.
pub fn set_whale_session_subagent_limits(
    session_id: &str,
    max_concurrent: usize,
    max_total: usize,
) {
    let value = SessionSubagentLimits {
        max_concurrent: max_concurrent.max(1),
        max_total: Some(max_total.max(1)),
    };
    limits()
        .write()
        .expect("Whale orchestration limit lock poisoned")
        .insert(session_id.to_owned(), value);
}

/// Forget an override when a host destroys a session.
pub fn clear_whale_session_subagent_limits(session_id: &str) {
    limits()
        .write()
        .expect("Whale orchestration limit lock poisoned")
        .remove(session_id);
}

pub(crate) fn whale_session_limit_provider() -> SessionSubagentLimitProvider {
    Arc::new(|session_id| {
        limits()
            .read()
            .expect("Whale orchestration limit lock poisoned")
            .get(session_id)
            .copied()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_are_session_scoped_and_clamped() {
        let session = format!("whale-orchestration-test-{}", std::process::id());
        set_whale_session_subagent_limits(&session, 0, 0);
        let provider = whale_session_limit_provider();
        assert_eq!(
            provider(&session),
            Some(SessionSubagentLimits {
                max_concurrent: 1,
                max_total: Some(1),
            })
        );
        clear_whale_session_subagent_limits(&session);
        assert_eq!(provider(&session), None);
    }
}
