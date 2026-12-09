mod routes;

use axum::Router;
use tokio::net::TcpListener;

pub async fn run(port: u16) -> std::io::Result<()> {
	let app = Router::new().merge(routes::router());
	let listener = TcpListener::bind(("0.0.0.0", port)).await?;

	info!("listening on http://{}", listener.local_addr()?);
	axum::serve(listener, app).await
}
