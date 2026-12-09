use askama::Template;
use axum::{
	Router,
	http::StatusCode,
	response::{Html, IntoResponse, Response},
	routing::get,
};

pub fn router() -> Router {
	Router::new().route("/", get(index))
}

fn render(t: impl Template) -> Response {
	match t.render() {
		Ok(html) => Html(html).into_response(),
		Err(e) => {
			error!("template failed: {e}");
			StatusCode::INTERNAL_SERVER_ERROR.into_response()
		}
	}
}

#[derive(Template)]
#[template(path = "index.html")]
struct Index<'a> {
	name: &'a str,
}

async fn index() -> Response {
	render(Index { name: "World" })
}
