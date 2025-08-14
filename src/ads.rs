use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};
use std::sync::Arc;

use crate::models::ads::*;
use crate::services::ads::AdService;
use crate::error::{AppError, Result};

pub fn create_ad_routes() -> Router<Arc<crate::AppState>> {
    Router::new()
        .route("/ads/start", post(start_ad))
        .route("/ads/complete", post(complete_ad))
        .route("/ads/stats/:user_id", get(get_ad_stats))
        .route("/ads/puzzle/progress/:user_id", get(get_puzzle_progress))
        .route("/ads/puzzle/claim", post(claim_puzzle_pack))
        .route("/ads/config/:placement", get(get_ad_config))
}

/// Start an ad interaction
async fn start_ad(
    State(state): State<Arc<crate::AppState>>,
    Json(request): Json<StartAdWithUserId>,
) -> Result<Json<StartAdResponse>> {
    let ad_service = AdService::new(state.db.clone());
    let response = ad_service.start_ad(&request.user_id, StartAdRequest {
        placement: request.placement,
        ad_provider: request.ad_provider,
        session_id: request.session_id,
        device_fingerprint: request.device_fingerprint,
        ip_address: None, // TODO: Extract from request headers
    }).await?;

    Ok(Json(response))
}

/// Complete an ad interaction and grant rewards
async fn complete_ad(
    State(state): State<Arc<crate::AppState>>,
    Json(request): Json<CompleteAdWithUserId>,
) -> Result<Json<CompleteAdResponse>> {
    let ad_service = AdService::new(state.db.clone());
    let response = ad_service.complete_ad(&request.user_id, CompleteAdRequest {
        interaction_id: request.interaction_id,
        watch_duration_seconds: request.watch_duration_seconds,
        ad_completed: request.ad_completed,
    }).await?;

    Ok(Json(response))
}

/// Get user's ad statistics
async fn get_ad_stats(
    State(state): State<Arc<crate::AppState>>,
    Path(user_id): Path<String>,
) -> Result<Json<AdUserStats>> {
    let ad_service = AdService::new(state.db.clone());
    let stats = ad_service.get_user_ad_stats(&user_id).await?;
    Ok(Json(stats))
}

/// Get user's puzzle progress
async fn get_puzzle_progress(
    State(state): State<Arc<crate::AppState>>,
    Path(user_id): Path<String>,
) -> Result<Json<PuzzleProgressResponse>> {
    let ad_service = AdService::new(state.db.clone());
    let progress = ad_service.get_puzzle_progress(&user_id).await?;
    Ok(Json(progress))
}

/// Claim a puzzle pack using collected pieces
async fn claim_puzzle_pack(
    State(state): State<Arc<crate::AppState>>,
    Json(request): Json<ClaimPuzzlePackWithUserId>,
) -> Result<Json<ClaimPuzzlePackResponse>> {
    let ad_service = AdService::new(state.db.clone());
    let response = ad_service.claim_puzzle_pack(&request.user_id, ClaimPuzzlePackRequest {
        pieces_to_use: request.pieces_to_use,
    }).await?;

    Ok(Json(response))
}

/// Get ad configuration for a placement
async fn get_ad_config(
    State(state): State<Arc<crate::AppState>>,
    Path(placement): Path<String>,
) -> Result<Json<Value>> {
    let ad_service = AdService::new(state.db.clone());
    
    // This is a simplified version - in production you might want more sophisticated config
    let config = match placement.as_str() {
        "daily_pack_ad" => json!({
            "placement": "daily_pack_ad",
            "reward_type": "dealcoins",
            "reward_amount": 10,
            "ad_type": "rewarded_video",
            "description": "Watch an ad to earn bonus DealCoins with your daily pack!"
        }),
        "puzzle_piece_ad" => json!({
            "placement": "puzzle_piece_ad",
            "reward_type": "puzzle_piece",
            "reward_amount": 1,
            "ad_type": "rewarded_video",
            "max_per_day": 10,
            "cooldown_minutes": 5,
            "description": "Watch an ad to earn a puzzle piece!"
        }),
        "dealcoin_earn_ad" => json!({
            "placement": "dealcoin_earn_ad",
            "reward_type": "dealcoins",
            "reward_amount": 25,
            "ad_type": "rewarded_video",
            "max_per_day": 10,
            "cooldown_minutes": 30,
            "description": "Watch an ad to earn DealCoins!"
        }),
        _ => {
            return Err(AppError::NotFound(format!("Ad config not found for placement: {}", placement)));
        }
    };

    Ok(Json(config))
}

// Extended request types that include user_id
#[derive(serde::Deserialize)]
struct StartAdWithUserId {
    user_id: String,
    placement: String,
    ad_provider: Option<String>,
    session_id: Option<String>,
    device_fingerprint: Option<String>,
}

#[derive(serde::Deserialize)]
struct CompleteAdWithUserId {
    user_id: String,
    interaction_id: uuid::Uuid,
    watch_duration_seconds: Option<i32>,
    ad_completed: bool,
}

#[derive(serde::Deserialize)]
struct ClaimPuzzlePackWithUserId {
    user_id: String,
    pieces_to_use: Option<i32>,
}
