use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::Json,
    routing::get,
    Router,
};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use tokio::net::TcpListener;

#[derive(Deserialize, Serialize, Clone)]
struct Quote {
    author: String,
    quote: String,
}

type Quotes = HashMap<String, Vec<Quote>>;

#[tokio::main]
async fn main() {
    let app = Router::new().route("/:lang", get(get_quotes));
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let listener = TcpListener::bind(format!("0.0.0.0:{}", port))
        .await
        .unwrap();
    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn get_quotes(
    Path(lang): Path<String>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<Vec<Quote>>, StatusCode> {
    let count = params
        .get("count")
        .and_then(|c| c.parse::<usize>().ok())
        .unwrap_or(1);

    let file = File::open("src/quotes.json").map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let reader = BufReader::new(file);
    let quotes: Quotes =
        serde_json::from_reader(reader).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    if let Some(lang_quotes) = quotes.get(&lang) {
        let mut rng = rand::thread_rng();
        let random_quotes = lang_quotes
            .choose_multiple(&mut rng, count)
            .cloned()
            .collect();
        Ok(Json(random_quotes))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}
