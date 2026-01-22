use std::{
    path::{Path, PathBuf},
    process::Stdio,
    sync::Arc,
};

use async_trait::async_trait;
use command_group::AsyncCommandGroup;
use futures::StreamExt;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use tokio::{fs, process::Command};
use ts_rs::TS;
use uuid::Uuid;
use workspace_utils::{
    msg_store::MsgStore,
    path::get_vibe_kanban_temp_dir,
    shell::resolve_executable_path_blocking,
};

use crate::{
    command::{CmdOverrides, CommandBuildError, CommandBuilder, apply_overrides},
    env::ExecutionEnv,
    executors::{
        AppendPrompt, AvailabilityInfo, ExecutorError, SpawnedChild, StandardCodingAgentExecutor,
    },
    logs::{
        NormalizedEntry, NormalizedEntryType, plain_text_processor::PlainTextLogProcessor,
        stderr_processor::normalize_stderr_logs, utils::EntryIndexProvider,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, JsonSchema, Default)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(use_ts_enum)]
pub enum RalphyMode {
    #[default]
    Task,
    Prd,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(use_ts_enum)]
pub enum RalphyEngine {
    Claude,
    Codex,
    Cursor,
    Opencode,
    Qwen,
    Droid,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS, JsonSchema)]
pub struct Ralphy {
    #[serde(default)]
    pub append_prompt: AppendPrompt,
    #[serde(default)]
    pub mode: RalphyMode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<RalphyEngine>,
    #[serde(flatten)]
    pub cmd: CmdOverrides,
}

impl Ralphy {
    fn build_command_builder(&self) -> Result<CommandBuilder, CommandBuildError> {
        let base = if cfg!(windows) { "ralphy.cmd" } else { "ralphy" };
        let mut builder = CommandBuilder::new(base);

        if let Some(engine) = &self.engine {
            builder = builder.extend_params([engine_flag(engine)]);
        }

        apply_overrides(builder, &self.cmd)
    }

    async fn build_dynamic_args(&self, prompt: &str) -> Result<Vec<String>, ExecutorError> {
        match self.mode {
            RalphyMode::Task => Ok(vec![prompt.to_string()]),
            RalphyMode::Prd => {
                let prd_path = Self::write_prd(prompt).await?;
                Ok(vec![
                    "--prd".to_string(),
                    prd_path.to_string_lossy().to_string(),
                ])
            }
        }
    }

    async fn write_prd(prompt: &str) -> Result<PathBuf, ExecutorError> {
        let base_dir = get_vibe_kanban_temp_dir().join("ralphy");
        fs::create_dir_all(&base_dir)
            .await
            .map_err(ExecutorError::Io)?;
        let prd_path = base_dir.join(format!("prd-{}.md", Uuid::new_v4()));
        fs::write(&prd_path, prompt)
            .await
            .map_err(ExecutorError::Io)?;
        Ok(prd_path)
    }
}

#[async_trait]
impl StandardCodingAgentExecutor for Ralphy {
    async fn spawn(
        &self,
        current_dir: &Path,
        prompt: &str,
        env: &ExecutionEnv,
    ) -> Result<SpawnedChild, ExecutorError> {
        let combined_prompt = self.append_prompt.combine_prompt(prompt);
        let dynamic_args = self.build_dynamic_args(&combined_prompt).await?;
        let command_parts = self
            .build_command_builder()?
            .build_follow_up(&dynamic_args)?;
        let (program_path, args) = command_parts.into_resolved().await?;

        let mut command = Command::new(program_path);
        command
            .kill_on_drop(true)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .current_dir(current_dir)
            .args(&args);

        #[cfg(windows)]
        {
            if let Ok(appdata) = std::env::var("APPDATA") {
                let npm_bin = PathBuf::from(appdata).join("npm");
                let current_path = std::env::var("PATH").unwrap_or_default();
                let new_path = format!("{};{}", npm_bin.display(), current_path);
                command.env("PATH", new_path);
            }
        }

        env.clone()
            .with_profile(&self.cmd)
            .apply_to_command(&mut command);

        let child = command.group_spawn()?;
        Ok(child.into())
    }

    async fn spawn_follow_up(
        &self,
        current_dir: &Path,
        prompt: &str,
        _session_id: &str,
        env: &ExecutionEnv,
    ) -> Result<SpawnedChild, ExecutorError> {
        self.spawn(current_dir, prompt, env).await
    }

    fn normalize_logs(&self, msg_store: Arc<MsgStore>, _worktree_path: &Path) {
        let entry_index_provider = EntryIndexProvider::start_from(&msg_store);
        normalize_stderr_logs(msg_store.clone(), entry_index_provider.clone());

        tokio::spawn(async move {
            let mut stdout_lines = msg_store.stdout_lines_stream();
            let mut processor = PlainTextLogProcessor::builder()
                .normalized_entry_producer(Box::new(|content: String| NormalizedEntry {
                    timestamp: None,
                    entry_type: NormalizedEntryType::AssistantMessage,
                    content,
                    metadata: None,
                }))
                .transform_lines(Box::new(|lines| {
                    lines.iter_mut().for_each(|line| {
                        *line = strip_ansi_escapes::strip_str(&line);
                    })
                }))
                .index_provider(entry_index_provider)
                .build();

            while let Some(Ok(line)) = stdout_lines.next().await {
                for patch in processor.process(line + "\n") {
                    msg_store.push_patch(patch);
                }
            }
        });
    }

    fn default_mcp_config_path(&self) -> Option<std::path::PathBuf> {
        None
    }

    fn get_availability_info(&self) -> AvailabilityInfo {
        let base = self
            .cmd
            .base_command_override
            .as_deref()
            .unwrap_or("ralphy");
        let program = base.split_whitespace().next().unwrap_or("ralphy");
        if Path::new(program).exists()
            || resolve_executable_path_blocking(program).is_some()
        {
            AvailabilityInfo::InstallationFound
        } else {
            AvailabilityInfo::NotFound
        }
    }
}

fn engine_flag(engine: &RalphyEngine) -> &'static str {
    match engine {
        RalphyEngine::Claude => "--claude",
        RalphyEngine::Codex => "--codex",
        RalphyEngine::Cursor => "--cursor",
        RalphyEngine::Opencode => "--opencode",
        RalphyEngine::Qwen => "--qwen",
        RalphyEngine::Droid => "--droid",
    }
}
