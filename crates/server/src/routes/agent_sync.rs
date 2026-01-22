use axum::{
    Json, Router,
    extract::State,
    routing::post,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;

use deployment::Deployment;
use services::services::{
    agent_sync::{
        AgentSyncApplyResult, AgentSyncError, AgentSyncService, AgentSyncUndoResult, LinkStatus,
    },
    config::{AgentSyncClient, AgentSyncScope},
};
use utils::response::ApiResponse;

use crate::{DeploymentImpl, error::ApiError};

pub fn router() -> Router<DeploymentImpl> {
    Router::new()
        .route("/agent-sync/status", post(get_status))
        .route("/agent-sync/apply", post(apply_sync))
        .route("/agent-sync/undo", post(undo_sync))
}

#[derive(Debug, Deserialize, TS)]
pub struct AgentSyncStatusRequest {
    pub scope: Option<AgentSyncScope>,
    pub repo_id: Option<Uuid>,
    pub clients: Option<Vec<AgentSyncClient>>,
}

#[derive(Debug, Serialize, TS)]
pub struct AgentSyncStatusResponse {
    pub statuses: Vec<LinkStatus>,
}

#[derive(Debug, Deserialize, TS)]
pub struct AgentSyncApplyRequest {
    pub scope: Option<AgentSyncScope>,
    pub repo_id: Option<Uuid>,
    pub clients: Option<Vec<AgentSyncClient>>,
    pub force: Option<bool>,
    pub copy_mode: Option<bool>,
}

#[derive(Debug, Serialize, TS)]
pub struct AgentSyncApplyResponse {
    pub results: Vec<AgentSyncApplyResult>,
}

#[derive(Debug, Deserialize, TS)]
pub struct AgentSyncUndoRequest {
    pub scope: Option<AgentSyncScope>,
    pub repo_id: Option<Uuid>,
}

#[derive(Debug, Serialize, TS)]
pub struct AgentSyncUndoResponse {
    pub results: Vec<AgentSyncUndoResult>,
}

async fn get_status(
    State(deployment): State<DeploymentImpl>,
    Json(payload): Json<AgentSyncStatusRequest>,
) -> Result<Json<ApiResponse<AgentSyncStatusResponse>>, ApiError> {
    let config = deployment.config().read().await;
    let scope = payload.scope.unwrap_or(config.agent_sync.scope);
    let clients = payload
        .clients
        .unwrap_or_else(|| config.agent_sync.clients.clone());
    let project_root = resolve_project_root(&deployment, scope, payload.repo_id).await?;

    let service = AgentSyncService::new();
    let statuses = service
        .get_status(scope, project_root.as_deref(), &clients)
        .map_err(map_sync_error)?;
    Ok(Json(ApiResponse::success(AgentSyncStatusResponse { statuses })))
}

async fn apply_sync(
    State(deployment): State<DeploymentImpl>,
    Json(payload): Json<AgentSyncApplyRequest>,
) -> Result<Json<ApiResponse<AgentSyncApplyResponse>>, ApiError> {
    let config = deployment.config().read().await;
    let scope = payload.scope.unwrap_or(config.agent_sync.scope);
    let clients = payload
        .clients
        .unwrap_or_else(|| config.agent_sync.clients.clone());
    let force = payload.force.unwrap_or(false);
    let copy_mode = payload.copy_mode.unwrap_or(config.agent_sync.copy_mode);
    let project_root = resolve_project_root(&deployment, scope, payload.repo_id).await?;

    let service = AgentSyncService::new();
    let results = service
        .apply(scope, project_root.as_deref(), &clients, force, copy_mode)
        .map_err(map_sync_error)?;
    Ok(Json(ApiResponse::success(AgentSyncApplyResponse { results })))
}

async fn undo_sync(
    State(deployment): State<DeploymentImpl>,
    Json(payload): Json<AgentSyncUndoRequest>,
) -> Result<Json<ApiResponse<AgentSyncUndoResponse>>, ApiError> {
    let config = deployment.config().read().await;
    let scope = payload.scope.unwrap_or(config.agent_sync.scope);
    let project_root = resolve_project_root(&deployment, scope, payload.repo_id).await?;

    let service = AgentSyncService::new();
    let results = service
        .undo(scope, project_root.as_deref())
        .map_err(map_sync_error)?;
    Ok(Json(ApiResponse::success(AgentSyncUndoResponse { results })))
}

async fn resolve_project_root(
    deployment: &DeploymentImpl,
    scope: AgentSyncScope,
    repo_id: Option<Uuid>,
) -> Result<Option<std::path::PathBuf>, ApiError> {
    if scope == AgentSyncScope::Project || scope == AgentSyncScope::Both {
        let repo_id = repo_id.ok_or_else(|| ApiError::BadRequest("repo_id is required".into()))?;
        let repo = deployment
            .repo()
            .get_by_id(&deployment.db().pool, repo_id)
            .await?;
        return Ok(Some(repo.path));
    }
    Ok(None)
}

fn map_sync_error(err: AgentSyncError) -> ApiError {
    match err {
        AgentSyncError::MissingProjectRoot => {
            ApiError::BadRequest("Project root required for project scope".to_string())
        }
        AgentSyncError::HomeDirNotFound => {
            ApiError::BadRequest("Home directory not found".to_string())
        }
        AgentSyncError::BackupManifestMissing(path) => ApiError::BadRequest(format!(
            "Backup manifest missing at {}",
            path.display()
        )),
        AgentSyncError::Io(err) => ApiError::Io(err),
        AgentSyncError::Json(err) => ApiError::BadRequest(format!(
            "Invalid backup manifest JSON: {err}"
        )),
    }
}
