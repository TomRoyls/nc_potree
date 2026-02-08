use tracing_subscriber::fmt::SubscriberBuilder;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::{EnvFilter, Registry};

/// Initialize tracing logger with configurable levels
pub fn init() -> anyhow::Result<()> {
    let filter = EnvFilter::try_new(
        &std::env::var("RUST_LOG").unwrap_or_else(|_| "nc_potree=info".to_string()),
    )?;

    let registry = Registry::new();

    let subscriber = SubscriberBuilder::default()
        .with_env_filter(filter)
        .finish();

    tracing::subscriber::set_global_default(subscriber);

    Ok(())
}
