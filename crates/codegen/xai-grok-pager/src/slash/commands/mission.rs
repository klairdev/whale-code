//! Native Whale mission commands for interactive sessions.

use agent_client_protocol as acp;
use whale_orchestrator::{EffortLevel, LaunchSpec, MissionKind};

use super::orchestration_effort::{
    current_effort, effort_description, fits_session_ceiling, session_effort_ceiling,
};
use crate::slash::command::{AppCtx, ArgItem, CommandExecCtx, CommandResult, SlashCommand};

pub struct MissionCommand {
    kind: MissionKind,
}

impl MissionCommand {
    pub const fn run() -> Self {
        Self {
            kind: MissionKind::Run,
        }
    }

    pub const fn review() -> Self {
        Self {
            kind: MissionKind::Review,
        }
    }

    pub const fn audit() -> Self {
        Self {
            kind: MissionKind::Audit,
        }
    }

    pub const fn swarm() -> Self {
        Self {
            kind: MissionKind::Swarm,
        }
    }

    fn default_task(&self) -> Option<&'static str> {
        match self.kind {
            MissionKind::Review => Some("Review the current uncommitted changes."),
            MissionKind::Audit => Some("Audit the current repository."),
            MissionKind::Run | MissionKind::Swarm => None,
        }
    }

    fn parse(&self, args: &str) -> Result<(EffortLevel, bool, String), String> {
        let mut effort = current_effort();
        let mut allow_edits = matches!(self.kind, MissionKind::Run | MissionKind::Swarm);
        let mut task = Vec::new();

        for token in args.split_whitespace() {
            if token == "--fix" {
                if matches!(self.kind, MissionKind::Review | MissionKind::Audit) {
                    allow_edits = true;
                    continue;
                }
                return Err(format!("{} does not accept --fix", self.usage()));
            }
            if task.is_empty() {
                if let Ok(parsed) = token.parse::<EffortLevel>() {
                    effort = parsed;
                    continue;
                }
            }
            task.push(token);
        }

        let task = if task.is_empty() {
            self.default_task().unwrap_or_default().to_string()
        } else {
            task.join(" ")
        };
        if task.is_empty() {
            return Err(format!("Usage: {}", self.usage()));
        }
        Ok((effort, allow_edits, task))
    }
}

impl SlashCommand for MissionCommand {
    fn name(&self) -> &str {
        self.kind.as_str()
    }

    fn aliases(&self) -> &[&str] {
        match self.kind {
            MissionKind::Review => &["code-review"],
            MissionKind::Audit => &["security-review"],
            MissionKind::Run | MissionKind::Swarm => &[],
        }
    }

    fn description(&self) -> &str {
        match self.kind {
            MissionKind::Run => "Build and verify a task end to end",
            MissionKind::Review => "Independent correctness review",
            MissionKind::Audit => "Architecture, reliability, and security audit",
            MissionKind::Swarm => "Release a bounded parallel pod",
        }
    }

    fn session_scoped(&self) -> bool {
        true
    }

    fn usage(&self) -> &str {
        match self.kind {
            MissionKind::Run => "/run [effort] <task>",
            MissionKind::Review => "/review [effort] [--fix] [target]",
            MissionKind::Audit => "/audit [effort] [--fix] [target]",
            MissionKind::Swarm => "/swarm [effort] <task>",
        }
    }

    fn takes_args(&self) -> bool {
        true
    }

    fn args_required(&self) -> bool {
        matches!(self.kind, MissionKind::Run | MissionKind::Swarm)
    }

    fn arg_placeholder(&self) -> Option<&str> {
        Some(match self.kind {
            MissionKind::Run => "[effort] <task>",
            MissionKind::Review => "[effort] [--fix] [target]",
            MissionKind::Audit => "[effort] [--fix] [target]",
            MissionKind::Swarm => "[effort] <task>",
        })
    }

    fn suggest_args(&self, _ctx: &AppCtx, _args_query: &str) -> Option<Vec<ArgItem>> {
        let mut items: Vec<ArgItem> = EffortLevel::ALL
            .into_iter()
            .map(|level| ArgItem {
                display: level.as_str().to_string(),
                match_text: level.as_str().to_string(),
                insert_text: level.as_str().to_string(),
                description: effort_description(level).to_string(),
            })
            .collect();
        if matches!(self.kind, MissionKind::Review | MissionKind::Audit) {
            items.push(ArgItem {
                display: "--fix".into(),
                match_text: "fix apply edit".into(),
                insert_text: "--fix".into(),
                description: "Apply validated findings and verify the result".into(),
            });
        }
        Some(items)
    }

    fn run(&self, ctx: &mut CommandExecCtx, args: &str) -> CommandResult {
        let (effort, allow_edits, task) = match self.parse(args) {
            Ok(parsed) => parsed,
            Err(error) => return CommandResult::Error(error),
        };
        let spec = match LaunchSpec::build(self.kind, task, effort, allow_edits) {
            Ok(spec) => spec,
            Err(error) => return CommandResult::Error(error.to_string()),
        };
        if !fits_session_ceiling(spec.profile.effort) {
            let ceiling = session_effort_ceiling();
            return CommandResult::Error(format!(
                "This mission resolves to {} effort, above the session's {ceiling} hard pod ceiling. Start a new session with `whale --effort {}`.",
                spec.profile.effort, spec.profile.effort
            ));
        }
        if let Some(session_id) = ctx.session_id {
            xai_grok_shell::agent::orchestration_limits::set_whale_session_subagent_limits(
                session_id.0.as_ref(),
                spec.profile.max_parallel_agents,
                spec.profile.max_total_agents,
            );
        }
        let display_text = format!("/{} {}", self.kind.as_str(), args.trim())
            .trim_end()
            .to_string();
        let contract = format!(
            "<whale_mission_contract>\n{}\n- Runtime scheduler limits for this session: {} parallel children, {} total child runs.\n</whale_mission_contract>\n\n{}",
            spec.system_rules,
            spec.profile.max_parallel_agents,
            spec.profile.max_total_agents,
            spec.prompt
        );

        CommandResult::InjectSkill {
            display_text,
            prompt_blocks: vec![acp::ContentBlock::Text(acp::TextContent::new(contract))],
            display_as_skill: false,
            scheduled_task_preview: None,
        }
    }
}

pub struct ProjectInitCommand;

impl SlashCommand for ProjectInitCommand {
    fn name(&self) -> &str {
        "init"
    }

    fn description(&self) -> &str {
        "Initialize or refine Whale project instructions"
    }

    fn usage(&self) -> &str {
        "/init [project context]"
    }

    fn takes_args(&self) -> bool {
        true
    }

    fn session_scoped(&self) -> bool {
        true
    }

    fn run(&self, _ctx: &mut CommandExecCtx, args: &str) -> CommandResult {
        let context = args.trim();
        let prompt = format!(
            "Initialize Whale for this repository. Inspect the project before writing. Create or refine WHALE.md with concise, repository-specific build, test, architecture, and safety guidance. Ensure .whale/config.toml and useful .whale/agents definitions exist. Preserve good existing instructions and never overwrite unrelated user content.{}",
            if context.is_empty() {
                String::new()
            } else {
                format!("\n\nAdditional project context:\n{context}")
            }
        );
        CommandResult::InjectSkill {
            display_text: if context.is_empty() {
                "/init".into()
            } else {
                format!("/init {context}")
            },
            prompt_blocks: vec![acp::ContentBlock::Text(acp::TextContent::new(prompt))],
            display_as_skill: false,
            scheduled_task_preview: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_defaults_to_read_only_medium_topology_under_auto() {
        let command = MissionCommand::review();
        let (effort, allow_edits, task) = command.parse("auto").unwrap();
        assert_eq!(effort, EffortLevel::Auto);
        assert!(!allow_edits);
        assert!(task.contains("uncommitted"));

        let models = crate::acp::model_state::ModelState::default();
        let mut ctx = super::super::tests::make_ctx(&models);
        match command.run(&mut ctx, "auto") {
            CommandResult::InjectSkill { prompt_blocks, .. } => {
                let debug = format!("{prompt_blocks:?}");
                assert!(debug.contains("read-only"));
                assert!(debug.contains("whale-reviewer"));
            }
            other => panic!("expected injected mission, got {other:?}"),
        }
    }

    #[test]
    fn audit_fix_allows_mutation_and_explicit_effort() {
        let command = MissionCommand::audit();
        let (effort, allow_edits, task) = command
            .parse("leviathan --fix authentication boundaries")
            .unwrap();
        assert_eq!(effort, EffortLevel::Leviathan);
        assert!(allow_edits);
        assert_eq!(task, "authentication boundaries");
    }

    #[test]
    fn run_requires_a_task() {
        assert!(MissionCommand::run().parse("").is_err());
        assert!(MissionCommand::swarm().parse("high").is_err());
    }
}
