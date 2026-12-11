use sailstats::db::Db;
use sailstats::http::{Limiteur, ReqwestFetch};
use sailstats::{app, AppState};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use std::{env, net::SocketAddr, path::PathBuf};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let bind = env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let dir = PathBuf::from(env::var("DATA_DIR").unwrap_or_else(|_| "/data".into()));
    std::fs::create_dir_all(&dir)?;
    let db = Db::ouvrir(&dir.join("sailstats.db"))?;
    let exclus: HashSet<String> = std::fs::read_to_string(dir.join("exclus.txt"))
        .unwrap_or_default()
        .lines()
        .filter_map(sailstats::recherche::licence_valide)
        .collect();
    let ffv = Arc::new(ReqwestFetch::new(Limiteur::new(Duration::from_secs(1)))?);
    let osm = Arc::new(ReqwestFetch::new(Limiteur::new(Duration::from_millis(1100)))?);
    let collecte = env::var("COLLECTE").as_deref() != Ok("0");
    let state = AppState::avec(db, ffv, osm, exclus, dir, collecte);
    let addr: SocketAddr = bind.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("sailstats prêt sur http://{addr} (collecte {})", if collecte { "active" } else { "désactivée" });
    axum::serve(listener, app(state))
        .with_graceful_shutdown(arret())
        .await?;
    Ok(())
}

/// Ctrl+C ou SIGTERM (envoyé par `docker stop`).
async fn arret() {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("signal SIGTERM");
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = term.recv() => {}
    }
}
