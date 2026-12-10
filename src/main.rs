use std::{env, net::SocketAddr};

use axum::{Router, http::StatusCode, response::IntoResponse, routing::get};
use rand::Rng;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let app = Router::new().route("/gen", get(generate_joke));

    let port = env::var("PORT")
        .unwrap_or_else(|_| "3000".to_owned())
        .parse::<u16>()?;
    let address = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(address).await?;

    println!("Joke API listening on http://{address}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn generate_joke() -> Result<impl IntoResponse, (StatusCode, &'static str)> {
    let source = rand::thread_rng().gen_range(0..3);
    let joke = match source {
        0 => tokio::task::spawn_blocking(|| {
            let mut api = jokeapi_rs::Joke::new();
            api.safe();
            api.fetch().joke()
        })
        .await
        .map_err(|_| (StatusCode::BAD_GATEWAY, "Joke service unavailable"))?,
        1 => rust_jokes::get_random_joke().to_owned(),
        _ => rusty_jokes::chuckle_norris(),
    };

    Ok((
        [(
            axum::http::header::CONTENT_TYPE,
            "text/plain; charset=utf-8",
        )],
        joke,
    ))
}
