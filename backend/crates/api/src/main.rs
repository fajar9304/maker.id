use maker_api::config::AppConfig;
use maker_api::routes::{build_router, AppState};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cfg = AppConfig::from_env();
    let db_connected = if let Some(ref db_url) = cfg.database_url {
        match maker_db::create_pool(db_url).await {
            Ok(pool) => {
                if let Err(err) = maker_db::run_migrations(&pool).await {
                    tracing::warn!(?err, "gagal menjalankan migrasi awal");
                    false
                } else {
                    true
                }
            }
            Err(err) => {
                tracing::warn!(
                    ?err,
                    "database belum terhubung; berjalan dalam mode tanpa DB"
                );
                false
            }
        }
    } else {
        false
    };

    let addr: SocketAddr = format!("{}:{}", cfg.host, cfg.port).parse()?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, db_connected, "maker-api listening");

    let app = build_router(AppState { db_connected }, &cfg.cors_origin);
    axum::serve(listener, app).await?;
    Ok(())
}
