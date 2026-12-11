use crate::state::AppState;
use serde::Deserialize;
use std::time::Duration;
use tokio::time::{interval, MissedTickBehavior};

pub const POLL_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Deserialize)]
pub struct PunishmentStats {
    #[serde(rename = "watchdog_lastMinute")]
    watchdog_last_minute: i64,
    #[serde(rename = "watchdog_rollingDaily")]
    watchdog_rolling_daily: i64,
    watchdog_total: i64,
    #[serde(rename = "staff_rollingDaily")]
    staff_rolling_daily: i64,
    staff_total: i64,
}

pub struct PunishmentTracker {
    state: AppState
}

impl PunishmentTracker {
    pub async fn new(state: AppState) -> Self {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS punishment_stats ( \
            id INTEGER PRIMARY KEY AUTOINCREMENT, \
            fetched_at INTEGER NOT NULL DEFAULT (unixepoch()), \
            watchdog_last_minute INTEGER NOT NULL, \
            watchdog_rolling_daily INTEGER NOT NULL, \
            watchdog_total INTEGER NOT NULL, \
            staff_rolling_daily INTEGER NOT NULL, \
            staff_total INTEGER NOT NULL)"
        ).execute(&state.db).await.expect("Failed to create punishment_stats table");

        Self { state }
    }

    pub async fn run(self) {
        let mut ticker = interval(POLL_INTERVAL);
        ticker.set_missed_tick_behavior(MissedTickBehavior::Skip);

        loop {
            ticker.tick().await;

            let stats = match self.fetch().await {
                Ok(stats) => stats,
                Err(err) => {
                    tracing::warn!("Failed to fetch punishment stats: {err}");
                    continue;
                }
            };

            if let Err(err) = self.store(&stats).await {
                tracing::error!("Failed to store punishment stats: {err}");
            }
        }
    }

    async fn fetch(&self) -> reqwest::Result<PunishmentStats> {
        self.state.http.get("https://api.hypixel.net/v2/punishmentstats")
            .header("API-Key", &self.state.hypixel_key)
            .send().await?
            .error_for_status()?
            .json().await
    }

    async fn store(&self, stats: &PunishmentStats) -> sqlx::Result<()> {
        sqlx::query(
            "INSERT INTO punishment_stats \
            (watchdog_last_minute, watchdog_rolling_daily, watchdog_total, staff_rolling_daily, staff_total) \
            VALUES (?, ?, ?, ?, ?)"
        )
            .bind(stats.watchdog_last_minute)
            .bind(stats.watchdog_rolling_daily)
            .bind(stats.watchdog_total)
            .bind(stats.staff_rolling_daily)
            .bind(stats.staff_total)
            .execute(&self.state.db).await?;

        Ok(())
    }
}