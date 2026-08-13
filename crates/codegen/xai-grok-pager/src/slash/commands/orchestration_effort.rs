//! `/effort` — choose how much orchestration Whale spends on future missions.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::slash::command::{AppCtx, ArgItem, CommandExecCtx, CommandResult, SlashCommand};
use whale_orchestrator::{EffortLevel, ExecutionProfile, session_envelope};

static CURRENT_EFFORT: AtomicU8 = AtomicU8::new(0);
// A slash command can narrow orchestration policy inside a live session, but
// it cannot safely recreate the scheduler with a larger admission envelope.
// The composition root sets this once at launch so the UI never promises a
// topology the runtime cannot admit.
static SESSION_EFFORT_CEILING: AtomicU8 = AtomicU8::new(4);

fn encode(level: EffortLevel) -> u8 {
    match level {
        EffortLevel::Auto => 0,
        EffortLevel::Low => 1,
        EffortLevel::Medium => 2,
        EffortLevel::High => 3,
        EffortLevel::Leviathan => 4,
    }
}

fn decode(value: u8) -> EffortLevel {
    match value {
        1 => EffortLevel::Low,
        2 => EffortLevel::Medium,
        3 => EffortLevel::High,
        4 => EffortLevel::Leviathan,
        _ => EffortLevel::Auto,
    }
}

pub fn current_effort() -> EffortLevel {
    decode(CURRENT_EFFORT.load(Ordering::Relaxed))
}

pub fn set_current_effort(level: EffortLevel) {
    CURRENT_EFFORT.store(encode(level), Ordering::Relaxed);
}

pub fn session_effort_ceiling() -> EffortLevel {
    decode(SESSION_EFFORT_CEILING.load(Ordering::Relaxed))
}

pub fn set_session_effort_ceiling(level: EffortLevel) {
    let explicit = match level {
        EffortLevel::Auto => EffortLevel::Leviathan,
        level => level,
    };
    SESSION_EFFORT_CEILING.store(encode(explicit), Ordering::Relaxed);
}

pub(crate) fn fits_session_ceiling(level: EffortLevel) -> bool {
    let resolved = match level {
        EffortLevel::Auto => EffortLevel::Leviathan,
        level => level,
    };
    encode(resolved) <= encode(session_effort_ceiling())
}

pub fn effort_badge(level: EffortLevel) -> &'static str {
    match level {
        EffortLevel::Auto => "pod:auto",
        EffortLevel::Low => "pod:low",
        EffortLevel::Medium => "pod:medium",
        EffortLevel::High => "pod:high",
        EffortLevel::Leviathan => "pod:leviathan",
    }
}

pub(crate) fn effort_description(level: EffortLevel) -> &'static str {
    match level {
        EffortLevel::Auto => "Scale automatically from one agent to a bounded pod",
        EffortLevel::Low => "One focused agent",
        EffortLevel::Medium => "Primary agent plus an independent reviewer",
        EffortLevel::High => "Planner, parallel builders, reviewer, and test agent",
        EffortLevel::Leviathan => "Full bounded pod with critics, security, and synthesis",
    }
}

pub struct EffortCommand;

impl SlashCommand for EffortCommand {
    fn name(&self) -> &str {
        "effort"
    }

    fn description(&self) -> &str {
        "Set Whale pod effort"
    }

    fn usage(&self) -> &str {
        "/effort [auto|low|medium|high|leviathan]"
    }

    fn takes_args(&self) -> bool {
        true
    }

    fn arg_placeholder(&self) -> Option<&str> {
        Some("[auto|low|medium|high|leviathan]")
    }

    fn suggest_args(&self, _ctx: &AppCtx, _args_query: &str) -> Option<Vec<ArgItem>> {
        let current = current_effort();
        Some(
            EffortLevel::ALL
                .into_iter()
                .map(|level| ArgItem {
                    display: if level == current {
                        format!("{} (active)", level.as_str())
                    } else {
                        level.as_str().to_string()
                    },
                    match_text: level.as_str().to_string(),
                    insert_text: level.as_str().to_string(),
                    description: effort_description(level).to_string(),
                })
                .collect(),
        )
    }

    fn run(&self, ctx: &mut CommandExecCtx, args: &str) -> CommandResult {
        let value = args.trim();
        if value.is_empty() {
            let current = current_effort();
            return CommandResult::Message(format!(
                "Pod effort: {} · {}",
                current,
                effort_description(current)
            ));
        }

        match value.parse::<EffortLevel>() {
            Ok(level) => {
                if !fits_session_ceiling(level) {
                    let ceiling = session_effort_ceiling();
                    return CommandResult::Error(format!(
                        "This session was launched with a {ceiling} hard pod ceiling. Start a new session with `whale --effort {level}` to raise it."
                    ));
                }
                set_current_effort(level);
                if let Some(session_id) = ctx.session_id {
                    let profile = match level {
                        EffortLevel::Auto => session_envelope(level),
                        explicit => ExecutionProfile::for_effort(explicit),
                    };
                    xai_grok_shell::agent::orchestration_limits::set_whale_session_subagent_limits(
                        session_id.0.as_ref(),
                        profile.max_parallel_agents,
                        profile.max_total_agents,
                    );
                }
                let ceiling = session_effort_ceiling();
                let ceiling_note = if level == ceiling {
                    String::new()
                } else {
                    format!(" · session ceiling: {ceiling}")
                };
                CommandResult::Message(format!(
                    "Pod effort: {} · {}{}",
                    level,
                    effort_description(level),
                    ceiling_note
                ))
            }
            Err(error) => CommandResult::Error(error.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[serial_test::serial]
    fn command_sets_and_reports_effort() {
        set_session_effort_ceiling(EffortLevel::Leviathan);
        let models = crate::acp::model_state::ModelState::default();
        let mut ctx = super::super::tests::make_ctx(&models);
        let result = EffortCommand.run(&mut ctx, "high");
        assert!(matches!(result, CommandResult::Message(message) if message.contains("high")));
        assert_eq!(current_effort(), EffortLevel::High);

        let result = EffortCommand.run(&mut ctx, "");
        assert!(matches!(result, CommandResult::Message(message) if message.contains("high")));
        set_current_effort(EffortLevel::Auto);
    }

    #[test]
    #[serial_test::serial]
    fn command_rejects_non_whale_effort() {
        let models = crate::acp::model_state::ModelState::default();
        let mut ctx = super::super::tests::make_ctx(&models);
        assert!(matches!(
            EffortCommand.run(&mut ctx, "ultra"),
            CommandResult::Error(message) if message.contains("leviathan")
        ));
    }

    #[test]
    #[serial_test::serial]
    fn command_cannot_raise_the_runtime_ceiling() {
        set_current_effort(EffortLevel::Low);
        set_session_effort_ceiling(EffortLevel::Low);
        let models = crate::acp::model_state::ModelState::default();
        let mut ctx = super::super::tests::make_ctx(&models);
        let result = EffortCommand.run(&mut ctx, "high");
        assert!(matches!(
            result,
            CommandResult::Error(message) if message.contains("hard pod ceiling")
        ));
        assert_eq!(current_effort(), EffortLevel::Low);
        set_session_effort_ceiling(EffortLevel::Leviathan);
        set_current_effort(EffortLevel::Auto);
    }
}
