use axum::{
    routing::{get, post, put},
    Router,
};
use tokio_cron_scheduler::{Job, JobScheduler};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod handlers;
mod var_store;

#[derive(Clone)]
struct AppState {
    var_store: var_store::VarStore,
}

pub async fn run_server() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let state = AppState {
        var_store: var_store::VarStore::new(),
    };

    if let Err(e) = schedule_maintenance_job(&state).await {
        eprintln!("Failed to schedule maintenance job: {}", e);
    }

    let admin_server = create_admin_server(&state).await;
    let public_server = create_public_server(&state).await;

    tokio::try_join!(admin_server, public_server).unwrap();
}

async fn schedule_maintenance_job(state: &AppState) -> Result<(), Box<dyn std::error::Error>> {
    let state = state.clone();

    let sched = JobScheduler::new().await?;
    let maintenance_job = Job::new_async("0 * * * * *", move |_uuid, _l| {
        let var_store = state.var_store.clone();
        Box::pin(async move {
            var_store.clean_older_than(10);
            tracing::info!("Maintenance job executed: cleaned old variables");
        })
    })?;

    sched.add(maintenance_job).await?;
    sched.start().await?;
    Ok(())
}

async fn create_admin_server(state: &AppState) -> tokio::task::JoinHandle<()> {
    let admin_api = Router::new()
        .route("/admin/health", get(handlers::admin_api::health_check))
        .with_state(state.clone());

    let admin_port = std::env::var("ADMIN_SERVER_PORT").unwrap_or_else(|_| "4000".to_string());
    let admin_addr = format!("0.0.0.0:{}", admin_port);
    let admin_listener = tokio::net::TcpListener::bind(&admin_addr).await.unwrap();
    tracing::info!("admin listening on {}", admin_addr);

    tokio::spawn(async move {
        axum::serve(admin_listener, admin_api)
            .with_graceful_shutdown(signal_shutdown())
            .await
            .unwrap();
    })
}

async fn create_public_server(state: &AppState) -> tokio::task::JoinHandle<()> {
    let public_api = Router::new()
        .route("/health", get(handlers::public_api::health_check))
        .route("/var", post(handlers::public_api::create_empty_var))
        .route(
            "/var/{initial_value}",
            post(handlers::public_api::create_var).get(handlers::public_api::get_var),
        )
        .route(
            "/var/{var_name}/{var_value}",
            put(handlers::public_api::set_var),
        )
        .with_state(state.clone());

    let public_port = std::env::var("PUBLIC_SERVER_PORT").unwrap_or_else(|_| "3000".to_string());
    let public_addr = format!("0.0.0.0:{}", public_port);
    let public_listener = tokio::net::TcpListener::bind(&public_addr).await.unwrap();
    tracing::info!("listening on {}", public_addr);

    tokio::spawn(async move {
        axum::serve(public_listener, public_api)
            .with_graceful_shutdown(signal_shutdown())
            .await
            .unwrap();
    })
}

async fn signal_shutdown() {
    tokio::signal::ctrl_c()
        .await
        .expect("failed to install CTRL+C signal handler");
}
