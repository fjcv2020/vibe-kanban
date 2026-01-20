use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use ts_rs::TS;

use crate::services::config::{AgentSyncClient, AgentSyncScope};

const DEFAULT_AGENTS: &str = "# AGENTS\n\nAdd shared agent instructions here.\n";

#[derive(Clone, Copy, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[ts(use_ts_enum)]
pub enum LinkStatusKind {
    Linked,
    Missing,
    Conflict,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct LinkTargetStatus {
    pub path: PathBuf,
    pub status: LinkStatusKind,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
pub struct LinkStatus {
    pub scope: AgentSyncScope,
    pub name: String,
    pub source: PathBuf,
    pub targets: Vec<LinkTargetStatus>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MappingKind {
    File,
    Dir,
}

#[derive(Clone, Debug)]
struct Mapping {
    name: String,
    source: PathBuf,
    targets: Vec<PathBuf>,
    kind: MappingKind,
}

#[derive(Debug, Serialize, Deserialize)]
struct BackupManifest {
    created_paths: Vec<PathBuf>,
    backed_up: Vec<BackupEntry>,
}

#[derive(Debug, Serialize, Deserialize)]
struct BackupEntry {
    original: PathBuf,
    backup: PathBuf,
}

#[derive(Debug)]
struct BackupSession {
    dir: PathBuf,
    manifest: BackupManifest,
    next_index: usize,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct AgentSyncApplyResult {
    pub scope: AgentSyncScope,
    pub applied: usize,
    pub skipped: usize,
    pub conflicts: usize,
    pub backup_dir: PathBuf,
}

#[derive(Debug, Serialize, Deserialize, TS)]
pub struct AgentSyncUndoResult {
    pub scope: AgentSyncScope,
    pub restored: usize,
    pub removed: usize,
    pub backup_dir: PathBuf,
}

#[derive(Debug, Error)]
pub enum AgentSyncError {
    #[error("Home directory not found")]
    HomeDirNotFound,
    #[error("Project root required for project scope")]
    MissingProjectRoot,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("Backup manifest not found at {0}")]
    BackupManifestMissing(PathBuf),
}

#[derive(Clone, Copy)]
struct Roots<'a> {
    canonical_root: PathBuf,
    claude_root: PathBuf,
    factory_root: PathBuf,
    codex_root: PathBuf,
    cursor_root: PathBuf,
    opencode_root: PathBuf,
    opencode_config_root: PathBuf,
    project_root: &'a Path,
    home_dir: PathBuf,
}

#[derive(Clone, Default)]
pub struct AgentSyncService;

impl AgentSyncService {
    pub fn new() -> Self {
        Self
    }

    pub fn get_status(
        &self,
        scope: AgentSyncScope,
        project_root: Option<&Path>,
        clients: &[AgentSyncClient],
    ) -> Result<Vec<LinkStatus>, AgentSyncError> {
        let mut results = Vec::new();
        for scope in expand_scope(scope) {
            let roots = resolve_roots(scope, project_root)?;
            let mappings = get_mappings(scope, &roots, clients)?;
            for mapping in mappings {
                let targets = mapping
                    .targets
                    .iter()
                    .map(|target| LinkTargetStatus {
                        path: target.clone(),
                        status: link_status(target, &mapping.source)
                            .unwrap_or(LinkStatusKind::Conflict),
                    })
                    .collect();
                results.push(LinkStatus {
                    scope,
                    name: mapping.name,
                    source: mapping.source,
                    targets,
                });
            }
        }
        Ok(results)
    }

    pub fn apply(
        &self,
        scope: AgentSyncScope,
        project_root: Option<&Path>,
        clients: &[AgentSyncClient],
        force: bool,
        copy_mode: bool,
    ) -> Result<Vec<AgentSyncApplyResult>, AgentSyncError> {
        let mut results = Vec::new();
        for scope in expand_scope(scope) {
            let roots = resolve_roots(scope, project_root)?;
            let mappings = get_mappings(scope, &roots, clients)?;
            let mut backup = create_backup_session(&roots.canonical_root)?;
            let mut applied = 0;
            let mut skipped = 0;
            let mut conflicts = 0;

            for mapping in mappings {
                ensure_source(&mapping, &mut backup)?;
                for target in &mapping.targets {
                    let status = link_status(target, &mapping.source)?;
                    match status {
                        LinkStatusKind::Linked => {
                            skipped += 1;
                        }
                        LinkStatusKind::Missing => {
                            create_target(
                                target,
                                &mapping.source,
                                mapping.kind,
                                copy_mode,
                                &mut backup,
                            )?;
                            applied += 1;
                        }
                        LinkStatusKind::Conflict => {
                            conflicts += 1;
                            if force {
                                backup_path(target, &mut backup)?;
                                create_target(
                                    target,
                                    &mapping.source,
                                    mapping.kind,
                                    copy_mode,
                                    &mut backup,
                                )?;
                                applied += 1;
                            } else {
                                skipped += 1;
                            }
                        }
                    }
                }
            }

            write_backup_manifest(&backup)?;
            results.push(AgentSyncApplyResult {
                scope,
                applied,
                skipped,
                conflicts,
                backup_dir: backup.dir.clone(),
            });
        }

        Ok(results)
    }

    pub fn undo(
        &self,
        scope: AgentSyncScope,
        project_root: Option<&Path>,
    ) -> Result<Vec<AgentSyncUndoResult>, AgentSyncError> {
        let mut results = Vec::new();
        for scope in expand_scope(scope) {
            let roots = resolve_roots(scope, project_root)?;
            let backup_dir = find_latest_backup_dir(&roots.canonical_root)?;
            let manifest_path = backup_dir.join("manifest.json");
            if !manifest_path.exists() {
                return Err(AgentSyncError::BackupManifestMissing(manifest_path));
            }
            let manifest_raw = fs::read_to_string(&manifest_path)?;
            let manifest: BackupManifest = serde_json::from_str(&manifest_raw)?;

            let mut removed = 0;
            for path in &manifest.created_paths {
                if path.exists() {
                    remove_path(path)?;
                    removed += 1;
                }
            }

            let mut restored = 0;
            for entry in &manifest.backed_up {
                if entry.backup.exists() {
                    if entry.original.exists() {
                        remove_path(&entry.original)?;
                    }
                    fs::rename(&entry.backup, &entry.original)?;
                    restored += 1;
                }
            }

            results.push(AgentSyncUndoResult {
                scope,
                restored,
                removed,
                backup_dir,
            });
        }

        Ok(results)
    }
}

fn expand_scope(scope: AgentSyncScope) -> Vec<AgentSyncScope> {
    match scope {
        AgentSyncScope::Both => vec![AgentSyncScope::Global, AgentSyncScope::Project],
        _ => vec![scope],
    }
}

fn resolve_roots<'a>(
    scope: AgentSyncScope,
    project_root: Option<&'a Path>,
) -> Result<Roots<'a>, AgentSyncError> {
    let home_dir = dirs::home_dir().ok_or(AgentSyncError::HomeDirNotFound)?;
    let project_root = match scope {
        AgentSyncScope::Global => project_root.unwrap_or_else(|| Path::new(".")),
        AgentSyncScope::Project => project_root.ok_or(AgentSyncError::MissingProjectRoot)?,
        AgentSyncScope::Both => project_root.unwrap_or_else(|| Path::new(".")),
    };

    let (canonical_root, claude_root, factory_root, codex_root, cursor_root, opencode_root) =
        match scope {
            AgentSyncScope::Global => (
                home_dir.join(".agents"),
                home_dir.join(".claude"),
                home_dir.join(".factory"),
                home_dir.join(".codex"),
                home_dir.join(".cursor"),
                home_dir.join(".opencode"),
            ),
            AgentSyncScope::Project | AgentSyncScope::Both => (
                project_root.join(".agents"),
                project_root.join(".claude"),
                project_root.join(".factory"),
                project_root.join(".codex"),
                project_root.join(".cursor"),
                project_root.join(".opencode"),
            ),
        };

    Ok(Roots {
        canonical_root,
        claude_root,
        factory_root,
        codex_root,
        cursor_root,
        opencode_root,
        opencode_config_root: home_dir.join(".config").join("opencode"),
        project_root,
        home_dir,
    })
}

fn get_mappings(
    scope: AgentSyncScope,
    roots: &Roots<'_>,
    clients: &[AgentSyncClient],
) -> Result<Vec<Mapping>, AgentSyncError> {
    let client_set: HashSet<AgentSyncClient> = clients.iter().copied().collect();
    let canonical_root = &roots.canonical_root;
    let claude_override = canonical_root.join("CLAUDE.md");
    let agents_fallback = canonical_root.join("AGENTS.md");
    let agents_source = if claude_override.exists() {
        claude_override
    } else {
        agents_fallback.clone()
    };

    let include_agent_files = scope == AgentSyncScope::Global;
    let mut mappings = Vec::new();

    if include_agent_files && client_set.contains(&AgentSyncClient::Claude) {
        mappings.push(Mapping {
            name: "claude-md".to_string(),
            source: agents_source,
            targets: vec![roots.claude_root.join("CLAUDE.md")],
            kind: MappingKind::File,
        });
    }

    if include_agent_files {
        let mut targets = Vec::new();
        if client_set.contains(&AgentSyncClient::Factory) {
            targets.push(roots.factory_root.join("AGENTS.md"));
        }
        if client_set.contains(&AgentSyncClient::Codex) {
            targets.push(roots.codex_root.join("AGENTS.md"));
        }
        if client_set.contains(&AgentSyncClient::Opencode) {
            targets.push(roots.opencode_config_root.join("AGENTS.md"));
        }
        if !targets.is_empty() {
            mappings.push(Mapping {
                name: "agents-md".to_string(),
                source: agents_fallback,
                targets,
                kind: MappingKind::File,
            });
        }
    }

    let mut command_targets = Vec::new();
    if client_set.contains(&AgentSyncClient::Claude) {
        command_targets.push(roots.claude_root.join("commands"));
    }
    if client_set.contains(&AgentSyncClient::Factory) {
        command_targets.push(roots.factory_root.join("commands"));
    }
    if client_set.contains(&AgentSyncClient::Codex) {
        command_targets.push(roots.codex_root.join("prompts"));
    }
    if client_set.contains(&AgentSyncClient::Opencode) {
        command_targets.push(roots.opencode_root.join("commands"));
    }
    if client_set.contains(&AgentSyncClient::Cursor) {
        command_targets.push(roots.cursor_root.join("commands"));
    }
    mappings.push(Mapping {
        name: "commands".to_string(),
        source: canonical_root.join("commands"),
        targets: command_targets,
        kind: MappingKind::Dir,
    });

    let mut hook_targets = Vec::new();
    if client_set.contains(&AgentSyncClient::Claude) {
        hook_targets.push(roots.claude_root.join("hooks"));
    }
    if client_set.contains(&AgentSyncClient::Factory) {
        hook_targets.push(roots.factory_root.join("hooks"));
    }
    if !hook_targets.is_empty() {
        mappings.push(Mapping {
            name: "hooks".to_string(),
            source: canonical_root.join("hooks"),
            targets: hook_targets,
            kind: MappingKind::Dir,
        });
    }

    let mut skill_targets = Vec::new();
    if client_set.contains(&AgentSyncClient::Claude) {
        skill_targets.push(roots.claude_root.join("skills"));
    }
    if client_set.contains(&AgentSyncClient::Factory) {
        skill_targets.push(roots.factory_root.join("skills"));
    }
    if client_set.contains(&AgentSyncClient::Codex) {
        skill_targets.push(roots.codex_root.join("skills"));
    }
    if client_set.contains(&AgentSyncClient::Opencode) {
        skill_targets.push(roots.opencode_root.join("skills"));
    }
    if client_set.contains(&AgentSyncClient::Cursor) {
        skill_targets.push(roots.cursor_root.join("skills"));
    }
    mappings.push(Mapping {
        name: "skills".to_string(),
        source: canonical_root.join("skills"),
        targets: skill_targets,
        kind: MappingKind::Dir,
    });

    Ok(mappings)
}

fn link_status(target: &Path, source: &Path) -> Result<LinkStatusKind, AgentSyncError> {
    if !target.exists() {
        return Ok(LinkStatusKind::Missing);
    }
    let meta = fs::symlink_metadata(target)?;
    if meta.file_type().is_symlink() {
        let link = fs::read_link(target)?;
        let resolved = if link.is_absolute() {
            link
        } else {
            target
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(link)
        };
        let source_abs = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
        let resolved_abs = fs::canonicalize(&resolved).unwrap_or(resolved);
        if resolved_abs == source_abs {
            return Ok(LinkStatusKind::Linked);
        }
    }
    Ok(LinkStatusKind::Conflict)
}

fn ensure_source(mapping: &Mapping, backup: &mut BackupSession) -> Result<(), AgentSyncError> {
    if mapping.source.exists() {
        return Ok(());
    }
    match mapping.kind {
        MappingKind::Dir => {
            fs::create_dir_all(&mapping.source)?;
            backup.manifest.created_paths.push(mapping.source.clone());
        }
        MappingKind::File => {
            if let Some(parent) = mapping.source.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&mapping.source, DEFAULT_AGENTS)?;
            backup.manifest.created_paths.push(mapping.source.clone());
        }
    }
    Ok(())
}

fn create_target(
    target: &Path,
    source: &Path,
    kind: MappingKind,
    copy_mode: bool,
    backup: &mut BackupSession,
) -> Result<(), AgentSyncError> {
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent)?;
    }
    if copy_mode {
        if kind == MappingKind::Dir {
            copy_recursively(source, target)?;
        } else {
            fs::copy(source, target)?;
        }
    } else {
        create_symlink(source, target, kind)?;
    }
    backup.manifest.created_paths.push(target.to_path_buf());
    Ok(())
}

fn create_symlink(source: &Path, target: &Path, kind: MappingKind) -> Result<(), AgentSyncError> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::{symlink_dir, symlink_file};
        match kind {
            MappingKind::Dir => symlink_dir(source, target)?,
            MappingKind::File => symlink_file(source, target)?,
        }
    }
    #[cfg(not(windows))]
    {
        use std::os::unix::fs::symlink;
        symlink(source, target)?;
    }
    Ok(())
}

fn remove_path(path: &Path) -> Result<(), AgentSyncError> {
    let meta = fs::symlink_metadata(path)?;
    if meta.is_dir() && !meta.file_type().is_symlink() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn copy_recursively(source: &Path, target: &Path) -> Result<(), AgentSyncError> {
    if source.is_dir() {
        fs::create_dir_all(target)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            let next_source = entry.path();
            let next_target = target.join(entry.file_name());
            copy_recursively(&next_source, &next_target)?;
        }
    } else {
        fs::copy(source, target)?;
    }
    Ok(())
}

fn create_backup_session(canonical_root: &Path) -> Result<BackupSession, AgentSyncError> {
    let backup_root = canonical_root.join("backup");
    fs::create_dir_all(&backup_root)?;
    let timestamp = chrono::Utc::now().format("%Y-%m-%dT%H-%M-%S").to_string();
    let dir = backup_root.join(timestamp);
    fs::create_dir_all(&dir)?;
    Ok(BackupSession {
        dir,
        manifest: BackupManifest {
            created_paths: Vec::new(),
            backed_up: Vec::new(),
        },
        next_index: 0,
    })
}

fn backup_path(target: &Path, backup: &mut BackupSession) -> Result<(), AgentSyncError> {
    if !target.exists() {
        return Ok(());
    }
    let backup_path = backup
        .dir
        .join(format!("backup_{}", backup.next_index));
    backup.next_index += 1;
    fs::rename(target, &backup_path)?;
    backup.manifest.backed_up.push(BackupEntry {
        original: target.to_path_buf(),
        backup: backup_path,
    });
    Ok(())
}

fn write_backup_manifest(backup: &BackupSession) -> Result<(), AgentSyncError> {
    let manifest_path = backup.dir.join("manifest.json");
    let raw = serde_json::to_string_pretty(&backup.manifest)?;
    fs::write(manifest_path, raw)?;
    Ok(())
}

fn find_latest_backup_dir(canonical_root: &Path) -> Result<PathBuf, AgentSyncError> {
    let backup_root = canonical_root.join("backup");
    if !backup_root.exists() {
        fs::create_dir_all(&backup_root)?;
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(&backup_root)?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.is_dir())
        .collect();
    entries.sort();
    entries
        .pop()
        .ok_or_else(|| AgentSyncError::BackupManifestMissing(backup_root.join("manifest.json")))
}
