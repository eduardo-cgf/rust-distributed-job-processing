use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    task_type: String,
    payload: Value,
}

#[derive(Debug, Serialize, Clone)]
pub struct Job {
    id: Uuid,
    task_type: String,
    payload: Value,
    status: String,
    created_at: u64,
}

#[derive(Debug, Serialize)]
struct ApiError {
    error: String,
}

pub fn job_routes() -> Router<AppState> {
    Router::new().route("/jobs", post(create_job))
}

async fn create_job(
    State(state): State<AppState>,
    Json(request): Json<CreateJobRequest>,
) -> Result<(StatusCode, Json<Job>), (StatusCode, Json<ApiError>)> {
    let task_type = request.task_type.trim();

    if task_type.is_empty() || task_type.len() > 100 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "task_type must contain between 1 and 100 characters".to_string(),
            }),
        ));
    }

    if !request.payload.is_object() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "payload must be a JSON object".to_string(),
            }),
        ));
    }

    let created_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let job = Job {
        id: Uuid::new_v4(),
        task_type: task_type.to_string(),
        payload: request.payload,
        status: "queued".to_string(),
        created_at,
    };

    state.jobs.write().await.insert(job.id, job.clone());

    tracing::info!(
        job_id = %job.id,
        task_type = %job.task_type,
        "Job created"
    );

    Ok((StatusCode::CREATED, Json(job)))
}
