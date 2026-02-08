pub mod config;
pub mod middleware;
pub mod routes;
pub mod models;

pub use config::AppConfig;
pub use routes::create_router;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    tracing::info!("Starting Nextcloud PointCloud ExApp");

    let config = AppConfig::from_env().await?;
    tracing::info!("Configuration loaded: {:?}", config);

    let addr = format!("{}:{}", config.host, config.port);
    let app = create_router(config.clone());
    let listener = tokio::net::TcpListener::bind(&addr).await?;

    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
