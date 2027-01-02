mod routes;

use axum::Router;
use tokio::net::TcpListener;
use tokio::signal;

pub async fn run(port: u16, ac: Router) -> std::io::Result<()> {
	let app = Router::new().merge(routes::router()).merge(ac);
	let listener = TcpListener::bind(("0.0.0.0", port)).await?;

	info!("listening on http://{}", listener.local_addr()?);
	axum::serve(listener, app).with_graceful_shutdown(shutdown()).await?;

	info!("server stopped");
	Ok(())
}

async fn shutdown() {
	let ctrl_c = async {
		if let Err(e) = signal::ctrl_c().await {
			error!("failed to listen for ctrl+c: {e}");
			std::future::pending::<()>().await;
		}
	};

	#[cfg(unix)]
	let terminate = async {
		match signal::unix::signal(signal::unix::SignalKind::terminate()) {
			Ok(mut s) => {
				s.recv().await;
			}
			Err(e) => {
				error!("failed to listen for SIGTERM: {e}");
				std::future::pending::<()>().await;
			}
		}
	};

	#[cfg(not(unix))]
	let terminate = std::future::pending::<()>();

	tokio::select! {
		_ = ctrl_c => {},
		_ = terminate => {},
	}

	info!("shutting down");
}
