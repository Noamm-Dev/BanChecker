use crate::punishment_tracker::POLL_INTERVAL;
use crate::state::AppState;
use crate::ApiResponse;
use axum::extract::State;
use axum::http::{header, HeaderName, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Serialize;
use sqlx::FromRow;
use std::time::{Duration, UNIX_EPOCH};

const RECENT_WINDOW: Duration = Duration::from_secs(5 * 60);

#[derive(Serialize, FromRow)]
pub struct PunishmentSnapshot {
    fetched_at: i64,
    watchdog_last_minute: i64,
    watchdog_rolling_daily: i64,
    watchdog_total: i64,
    staff_rolling_daily: i64,
    staff_total: i64,
}

#[derive(Serialize, FromRow)]
pub struct RecentPunishments {
    since: i64,
    until: i64,
    watchdog: i64,
    staff: i64,
}

pub async fn punishments(State(state): State<AppState>) -> Response {
    let snapshot = sqlx::query_as::<_, PunishmentSnapshot>(
        "SELECT fetched_at, watchdog_last_minute, watchdog_rolling_daily, watchdog_total, staff_rolling_daily, staff_total \
        FROM punishment_stats ORDER BY id DESC LIMIT 1"
    ).fetch_optional(&state.db).await;

    let snapshot = match snapshot {
        Ok(Some(snapshot)) => snapshot,
        Ok(None) => return error(StatusCode::SERVICE_UNAVAILABLE, "No punishment stats fetched yet"),
        Err(err) => {
            tracing::error!("Failed to read punishment stats: {err}");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Database error");
        }
    };

    cached(snapshot.fetched_at, snapshot)
}

pub async fn recent_punishments(State(state): State<AppState>) -> Response {
    let recent = sqlx::query_as::<_, RecentPunishments>(
        "WITH latest AS (SELECT * FROM punishment_stats ORDER BY id DESC LIMIT 1), \
        past AS (SELECT * FROM punishment_stats WHERE fetched_at <= (SELECT fetched_at FROM latest) - ? ORDER BY id DESC LIMIT 1) \
        SELECT past.fetched_at AS since, latest.fetched_at AS until, \
        latest.watchdog_total - past.watchdog_total AS watchdog, \
        latest.staff_total - past.staff_total AS staff \
        FROM latest, past"
    ).bind(RECENT_WINDOW.as_secs() as i64).fetch_optional(&state.db).await;

    let recent = match recent {
        Ok(Some(recent)) => recent,
        Ok(None) => return error(StatusCode::SERVICE_UNAVAILABLE, "Not enough punishment stats fetched yet"),
        Err(err) => {
            tracing::error!("Failed to read recent punishments: {err}");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "Database error");
        }
    };

    cached(recent.until, recent)
}

fn cached<T: Serialize>(fetched_at: i64, data: T) -> Response {
    let now = UNIX_EPOCH.elapsed().expect("System clock is before UNIX epoch").as_secs() as i64;
    let ttl = (POLL_INTERVAL.as_secs() as i64 - (now - fetched_at)).max(0);

    (
        [
            (header::CACHE_CONTROL, format!("public, s-maxage={ttl}")),
            (HeaderName::from_static("updates_in"), ttl.to_string()),
        ],
        Json(ApiResponse::Ok { success: true, data })
    ).into_response()
}

fn error(status: StatusCode, message: &str) -> Response {
    (
        status,
        [(header::CACHE_CONTROL, "no-store")],
        Json(ApiResponse::<()>::Err { success: false, error: message.to_string() })
    ).into_response()
}