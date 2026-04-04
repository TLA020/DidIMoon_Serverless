use axum::{Json, Router, routing::get};
use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize, Clone)]
struct MoonEntry {
    coin: &'static str,
    symbol: &'static str,
    gain_percent: f64,
    invested_usd: f64,
    value_usd: f64,
    timestamp: DateTime<Utc>,
}

#[derive(Serialize)]
struct MoonDashboard {
    leaderboard: Vec<MoonEntry>,
    biggest_moons: Vec<MoonEntry>,
    last_moons: Vec<MoonEntry>,
}

fn moon_data() -> Vec<MoonEntry> {
    vec![
        MoonEntry {
            coin: "Bitcoin",
            symbol: "BTC",
            gain_percent: 2320.4,
            invested_usd: 100.0,
            value_usd: 2420.4,
            timestamp: Utc::now(),
        },
        MoonEntry {
            coin: "Solana",
            symbol: "SOL",
            gain_percent: 780.2,
            invested_usd: 250.0,
            value_usd: 2200.5,
            timestamp: Utc::now(),
        },
        MoonEntry {
            coin: "Dogecoin",
            symbol: "DOGE",
            gain_percent: 520.1,
            invested_usd: 80.0,
            value_usd: 496.1,
            timestamp: Utc::now(),
        },
    ]
}

async fn health() -> &'static str {
    "ok"
}

fn by_leaderboard(mut data: Vec<MoonEntry>) -> Vec<MoonEntry> {
    data.sort_by(|a, b| {
        b.gain_percent
            .partial_cmp(&a.gain_percent)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    data
}

fn by_biggest_moons(mut data: Vec<MoonEntry>) -> Vec<MoonEntry> {
    data.sort_by(|a, b| {
        (b.value_usd - b.invested_usd)
            .partial_cmp(&(a.value_usd - a.invested_usd))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    data
}

fn by_last_moons(mut data: Vec<MoonEntry>) -> Vec<MoonEntry> {
    data.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    data
}

async fn leaderboard() -> Json<Vec<MoonEntry>> {
    Json(by_leaderboard(moon_data()))
}

async fn biggest_moons() -> Json<Vec<MoonEntry>> {
    Json(by_biggest_moons(moon_data()))
}

async fn last_moons() -> Json<Vec<MoonEntry>> {
    Json(by_last_moons(moon_data()))
}

async fn dashboard() -> Json<MoonDashboard> {
    let data = moon_data();

    Json(MoonDashboard {
        leaderboard: by_leaderboard(data.clone()),
        biggest_moons: by_biggest_moons(data.clone()),
        last_moons: by_last_moons(data),
    })
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/health", get(health))
        .route("/api/leaderboard", get(leaderboard))
        .route("/api/biggest-moons", get(biggest_moons))
        .route("/api/last-moons", get(last_moons))
        .route("/api/dashboard", get(dashboard));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("failed to bind to port 8080");

    axum::serve(listener, app)
        .await
        .expect("server failed unexpectedly");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaderboard_is_sorted_desc_by_gain() {
        let data = moon_data();
        let sorted = by_leaderboard(data.clone());

        assert!(
            sorted.windows(2).all(|w| w[0].gain_percent >= w[1].gain_percent),
            "leaderboard should be sorted descending by gain percent"
        );
    }
}
