//! DeepSeek-native orchestration policy for Whale Code.
//!
//! DeepSeek's wire-level reasoning effort and Whale's execution topology are
//! deliberately separate. A user asking for `leviathan` is asking Whale to
//! change how work is decomposed, isolated, reviewed, and verified—not to
//! smuggle an unsupported value into the DeepSeek API.

use std::{fmt, str::FromStr};

use serde::Serialize;
use whale_deepseek::{DeepSeekModel, ReasoningEffort};

/// User-facing amount of compute and independent scrutiny to spend.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum EffortLevel {
    /// Resolve locally from mission type and task complexity.
    #[default]
    Auto,
    /// One focused coding agent.
    Low,
    /// Primary agent plus an independent reviewer.
    Medium,
    /// Planner, parallel builders, reviewer, and verification specialist.
    High,
    /// A bounded pod with independent builders, critics, test, security, and synthesis.
    Leviathan,
}

impl EffortLevel {
    pub const ALL: [Self; 5] = [
        Self::Auto,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Leviathan,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Leviathan => "leviathan",
        }
    }
}

impl fmt::Display for EffortLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EffortLevel {
    type Err = ParseEffortError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "low" => Ok(Self::Low),
            "medium" => Ok(Self::Medium),
            "high" => Ok(Self::High),
            "leviathan" | "max" => Ok(Self::Leviathan),
            _ => Err(ParseEffortError(value.to_owned())),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("unsupported orchestration effort `{0}`; expected auto, low, medium, high, or leviathan")]
pub struct ParseEffortError(String);

/// First-class Whale workflows. These are execution contracts, not prompt aliases.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MissionKind {
    Run,
    Review,
    Audit,
    Swarm,
}

impl MissionKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Review => "review",
            Self::Audit => "audit",
            Self::Swarm => "swarm",
        }
    }
}

/// A role made available to the primary agent for a mission.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentRole {
    Planner,
    Researcher,
    Builder,
    Reviewer,
    Test,
    Security,
    Coordinator,
}

impl AgentRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Planner => "planner",
            Self::Researcher => "researcher",
            Self::Builder => "builder",
            Self::Reviewer => "reviewer",
            Self::Test => "test",
            Self::Security => "security",
            Self::Coordinator => "coordinator",
        }
    }
}

/// Hard execution limits selected before model inference starts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionProfile {
    pub effort: EffortLevel,
    pub primary_model: DeepSeekModel,
    pub thinking_effort: ReasoningEffort,
    pub max_parallel_agents: usize,
    pub max_total_agents: usize,
    pub max_turns: u32,
    pub independent_review_passes: u8,
    pub isolate_builders: bool,
    pub roles: Vec<AgentRole>,
}

impl ExecutionProfile {
    pub fn for_effort(effort: EffortLevel) -> Self {
        debug_assert_ne!(effort, EffortLevel::Auto);
        match effort {
            EffortLevel::Low => Self {
                effort,
                primary_model: DeepSeekModel::V4Flash,
                thinking_effort: ReasoningEffort::High,
                max_parallel_agents: 1,
                max_total_agents: 1,
                max_turns: 40,
                independent_review_passes: 0,
                isolate_builders: false,
                roles: vec![AgentRole::Builder],
            },
            EffortLevel::Medium => Self {
                effort,
                primary_model: DeepSeekModel::V4Pro,
                thinking_effort: ReasoningEffort::High,
                max_parallel_agents: 2,
                max_total_agents: 2,
                max_turns: 72,
                independent_review_passes: 1,
                isolate_builders: false,
                roles: vec![AgentRole::Builder, AgentRole::Reviewer],
            },
            EffortLevel::High => Self {
                effort,
                primary_model: DeepSeekModel::V4Pro,
                thinking_effort: ReasoningEffort::Max,
                max_parallel_agents: 5,
                max_total_agents: 6,
                max_turns: 112,
                independent_review_passes: 2,
                isolate_builders: true,
                roles: vec![
                    AgentRole::Planner,
                    AgentRole::Builder,
                    AgentRole::Reviewer,
                    AgentRole::Test,
                    AgentRole::Coordinator,
                ],
            },
            EffortLevel::Leviathan => Self {
                effort,
                primary_model: DeepSeekModel::V4Pro,
                thinking_effort: ReasoningEffort::Max,
                max_parallel_agents: 8,
                max_total_agents: 12,
                max_turns: 180,
                independent_review_passes: 3,
                isolate_builders: true,
                roles: vec![
                    AgentRole::Planner,
                    AgentRole::Researcher,
                    AgentRole::Builder,
                    AgentRole::Reviewer,
                    AgentRole::Test,
                    AgentRole::Security,
                    AgentRole::Coordinator,
                ],
            },
            EffortLevel::Auto => unreachable!("auto must be resolved before profile creation"),
        }
    }
}

/// Maximum safe runtime envelope for a session-level effort choice.
///
/// `auto` needs room to scale after the user supplies a task, so it receives
/// Leviathan's hard caps while the policy still starts with one agent and only
/// spends the extra budget when the task warrants it.
pub fn session_envelope(requested: EffortLevel) -> ExecutionProfile {
    ExecutionProfile::for_effort(match requested {
        EffortLevel::Auto => EffortLevel::Leviathan,
        explicit => explicit,
    })
}

/// Stable session policy injected before the first user turn.
pub fn render_session_policy(requested: EffortLevel) -> String {
    let topology = match requested {
        EffortLevel::Auto => {
            "For each task, choose the smallest sufficient topology: low for a focused change, medium when an independent review adds value, high for broad or risky multi-part work, and leviathan only for genuinely complex or security-critical work. Start with one agent and expand only when decomposition or independent evidence improves the result."
        }
        EffortLevel::Low => {
            "Work as one focused primary agent. Do not delegate. Inspect, implement, and verify directly."
        }
        EffortLevel::Medium => {
            "Use the primary agent for implementation and one independent whale-reviewer before declaring completion."
        }
        EffortLevel::High => {
            "Plan first. Parallelize genuinely independent research or implementation, then use whale-reviewer and whale-test before synthesis."
        }
        EffortLevel::Leviathan => {
            "Release a bounded pod when useful: planner, researchers, independent builders, whale-reviewer critics, whale-test, whale-security, then primary-agent synthesis. Stop spawning when evidence converges."
        }
    };
    format!(
        "Whale session policy:\n- Orchestration effort: {requested}. DeepSeek thinking effort is a separate control.\n- Use only DeepSeek models exposed by Whale. Never route to another model family or provider.\n- {topology}\n- Keep delegation bounded, give each child a precise non-overlapping task, and independently verify integrated work.\n- Never claim completion while required tests or checks are failing or unrun."
    )
}

/// Why `auto` selected a topology. Kept deterministic and inspectable.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EffortSelection {
    pub requested: EffortLevel,
    pub resolved: EffortLevel,
    pub complexity_score: u8,
    pub reasons: Vec<&'static str>,
}

pub fn select_effort(requested: EffortLevel, mission: MissionKind, task: &str) -> EffortSelection {
    if requested != EffortLevel::Auto {
        return EffortSelection {
            requested,
            resolved: requested,
            complexity_score: 0,
            reasons: vec!["explicit user selection"],
        };
    }

    let normalized = task.to_ascii_lowercase();
    let mut score = match mission {
        MissionKind::Run => 1,
        MissionKind::Review => 3,
        MissionKind::Audit => 6,
        MissionKind::Swarm => 7,
    };
    let mut reasons = vec![match mission {
        MissionKind::Run => "implementation mission",
        MissionKind::Review => "independent review mission",
        MissionKind::Audit => "broad audit mission",
        MissionKind::Swarm => "explicit swarm mission",
    }];

    let high_risk = [
        "security",
        "authentication",
        "authorization",
        "permission",
        "sandbox",
        "payment",
        "database migration",
        "data loss",
        "concurrency",
        "cryptograph",
    ];
    if high_risk.iter().any(|needle| normalized.contains(needle)) {
        score += 3;
        reasons.push("high-risk domain");
    }

    let broad_change = [
        "across the repo",
        "entire codebase",
        "architecture",
        "redesign",
        "rewrite",
        "migrate",
        "multi-package",
        "cross-platform",
    ];
    if broad_change
        .iter()
        .any(|needle| normalized.contains(needle))
    {
        score += 3;
        reasons.push("broad codebase change");
    }

    if task.split_whitespace().count() >= 80 {
        score += 2;
        reasons.push("detailed task specification");
    }

    let resolved = match score {
        0..=2 => EffortLevel::Low,
        3..=5 => EffortLevel::Medium,
        6..=8 => EffortLevel::High,
        _ => EffortLevel::Leviathan,
    };

    EffortSelection {
        requested,
        resolved,
        complexity_score: score,
        reasons,
    }
}

/// Fully resolved launch contract consumed by the CLI/runtime boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchSpec {
    pub mission: MissionKind,
    pub task: String,
    pub selection: EffortSelection,
    pub profile: ExecutionProfile,
    pub allow_edits: bool,
    pub prompt: String,
    pub system_rules: String,
}

impl LaunchSpec {
    pub fn build(
        mission: MissionKind,
        task: impl Into<String>,
        requested: EffortLevel,
        allow_edits: bool,
    ) -> Result<Self, LaunchSpecError> {
        let task = task.into();
        let task = task.trim();
        if task.is_empty() {
            return Err(LaunchSpecError::EmptyTask);
        }
        if mission == MissionKind::Run && !allow_edits {
            return Err(LaunchSpecError::RunRequiresEdits);
        }

        let selection = select_effort(requested, mission, task);
        let profile = ExecutionProfile::for_effort(selection.resolved);
        let system_rules = render_system_rules(mission, &profile, allow_edits);
        let prompt = render_prompt(mission, task, &profile, allow_edits);

        Ok(Self {
            mission,
            task: task.to_owned(),
            selection,
            profile,
            allow_edits,
            prompt,
            system_rules,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LaunchSpecError {
    #[error("a task is required")]
    EmptyTask,
    #[error("run missions require edit permission")]
    RunRequiresEdits,
}

fn render_system_rules(
    mission: MissionKind,
    profile: &ExecutionProfile,
    allow_edits: bool,
) -> String {
    let roles = profile
        .roles
        .iter()
        .map(|role| role.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    let mutation_rule = if allow_edits {
        "You may edit files inside the approved workspace. Keep changes scoped and reversible."
    } else {
        "This mission is read-only. Do not edit files, create commits, or mutate external systems."
    };

    format!(
        "Whale execution contract:\n\
         - Mission: {}. Orchestration effort: {}.\n\
         - Use only DeepSeek models exposed by this runtime; never request another provider or model family.\n\
         - Available role topology: {roles}. Maximum parallel children: {}. Maximum child runs: {}.\n\
         - {}\n\
         - Inspect evidence before acting. Run relevant tests and checks after changes.\n\
         - Do not claim success while required verification is failing or incomplete.\n\
         - Keep the final report concise: outcome, verification, and any remaining risk.",
        mission.as_str(),
        profile.effort,
        profile.max_parallel_agents,
        profile.max_total_agents,
        mutation_rule,
    )
}

fn render_prompt(
    mission: MissionKind,
    task: &str,
    profile: &ExecutionProfile,
    allow_edits: bool,
) -> String {
    let orchestration = match profile.effort {
        EffortLevel::Low => {
            "Work as one focused agent. Do not spawn subagents. Inspect the evidence, execute the mission within its mutation boundary, verify the result, and report."
        }
        EffortLevel::Medium => {
            "Execute the mission with the primary agent, then spawn one `whale-reviewer` independent reviewer. Address validated findings when mutation is allowed and rerun verification."
        }
        EffortLevel::High => {
            "Plan first with `plan`. Delegate independent research to `explore`, separable implementation to `general-purpose`, review to `whale-reviewer`, and verification to `whale-test`, in parallel where safe. Use isolated worktrees for conflicting builders. Synthesize results and verify the integrated change."
        }
        EffortLevel::Leviathan => {
            "Release a bounded pod: `plan` for architecture, `explore` for research, multiple `general-purpose` builders for separable hypotheses, `whale-test` and `whale-security` specialists, independent `whale-reviewer` critics, then primary-agent synthesis. Prefer parallel work and isolated worktrees. Stop spawning when evidence converges; integrate only the strongest verified result."
        }
        EffortLevel::Auto => unreachable!(),
    };
    let mission_instruction = match mission {
        MissionKind::Run => "Complete the requested engineering task end to end.",
        MissionKind::Review => {
            if allow_edits {
                "Review the target for correctness and maintainability, apply only validated fixes, then verify them."
            } else {
                "Review the target for correctness and maintainability. Report only evidence-backed findings; do not modify it."
            }
        }
        MissionKind::Audit => {
            if allow_edits {
                "Audit architecture, security boundaries, reliability, tests, and operability. Apply validated fixes and verify them."
            } else {
                "Audit architecture, security boundaries, reliability, tests, and operability. Produce an evidence-backed report without modifications."
            }
        }
        MissionKind::Swarm => {
            "Decompose the task into genuinely independent units, execute them with the configured pod, integrate safely, and verify the whole result."
        }
    };

    format!("{mission_instruction}\n\n{orchestration}\n\nUser task:\n{task}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_public_effort_levels() {
        for level in EffortLevel::ALL {
            assert_eq!(level.as_str().parse(), Ok(level));
        }
        assert_eq!("max".parse(), Ok(EffortLevel::Leviathan));
        assert!("ultra".parse::<EffortLevel>().is_err());
    }

    #[test]
    fn profiles_scale_topology_not_provider_family() {
        let low = ExecutionProfile::for_effort(EffortLevel::Low);
        let leviathan = ExecutionProfile::for_effort(EffortLevel::Leviathan);

        assert_eq!(low.max_total_agents, 1);
        assert!(leviathan.max_parallel_agents > low.max_parallel_agents);
        assert!(leviathan.roles.contains(&AgentRole::Security));
        assert!(DeepSeekModel::ALL.contains(&low.primary_model));
        assert!(DeepSeekModel::ALL.contains(&leviathan.primary_model));
    }

    #[test]
    fn auto_session_policy_has_leviathan_ceiling_not_leviathan_default() {
        let envelope = session_envelope(EffortLevel::Auto);
        let policy = render_session_policy(EffortLevel::Auto);
        assert_eq!(envelope.effort, EffortLevel::Leviathan);
        assert!(policy.contains("smallest sufficient topology"));
        assert!(policy.contains("Start with one agent"));
    }

    #[test]
    fn auto_is_deterministic_and_risk_sensitive() {
        let simple = select_effort(
            EffortLevel::Auto,
            MissionKind::Run,
            "rename one local variable",
        );
        let risky = select_effort(
            EffortLevel::Auto,
            MissionKind::Audit,
            "redesign authentication, sandbox permissions, and concurrency across the repo",
        );
        assert_eq!(simple.resolved, EffortLevel::Low);
        assert_eq!(risky.resolved, EffortLevel::Leviathan);
    }

    #[test]
    fn auto_review_gets_an_independent_reviewer() {
        let selection = select_effort(
            EffortLevel::Auto,
            MissionKind::Review,
            "review the current diff",
        );
        let profile = ExecutionProfile::for_effort(selection.resolved);
        assert_eq!(selection.resolved, EffortLevel::Medium);
        assert!(profile.roles.contains(&AgentRole::Reviewer));
        assert_eq!(profile.independent_review_passes, 1);
    }

    #[test]
    fn read_only_missions_are_explicit() {
        let spec = LaunchSpec::build(
            MissionKind::Review,
            "review the current diff",
            EffortLevel::Medium,
            false,
        )
        .unwrap();
        assert!(spec.system_rules.contains("read-only"));
        assert!(spec.prompt.contains("do not modify"));
    }

    #[test]
    fn launch_spec_serializes_for_dry_run_and_ci() {
        let spec = LaunchSpec::build(
            MissionKind::Swarm,
            "migrate the workspace",
            EffortLevel::High,
            true,
        )
        .unwrap();
        let json = serde_json::to_value(spec).unwrap();
        assert_eq!(json["profile"]["primaryModel"], "deepseek-v4-pro");
        assert_eq!(json["selection"]["resolved"], "high");
    }
}
