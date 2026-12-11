use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use job_database::Job;
use serde::Deserialize;
use serde_json::Value;

use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreateJobRequest {
    task_type: String,
    payload: Value,
}

#[derive(Debug, serde::Serialize)]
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

    if task_type.is_empty() || task_type.chars().count() > 100 {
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

    let job = state
        .database
        .create_job(task_type, request.payload)
        .await
        .map_err(|error| {
            tracing::error!(
                error = %error,
                "Failed to persist job"
            );

            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError {
                    error: "failed to create job".to_string(),
                }),
            )
        })?;

    tracing::info!(
        job_id = %job.id,
        task_type = %job.task_type,
        "Job created and persisted"
    );

    Ok((StatusCode::CREATED, Json(job)))
}
