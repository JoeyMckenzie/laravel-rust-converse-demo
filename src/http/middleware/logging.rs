use laravel::context;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// Tags every log line in a request, and every job it queues, with who made it and where they were.
#[middleware]
pub async fn log_context(request: Request, next: Next) -> Response {
    match request.user::<User>().await {
        Ok(Some(user)) => context::add("user", user.id),
        Ok(None) => {}
        Err(error) => tracing::warn!(%error, "The user couldn't be resolved for log context"),
    }

    if let Some(workspace) = request.route("workspace") {
        context::add("workspace", workspace);
    }
    if let Some(channel) = request.route("channel") {
        context::add("channel", channel);
    }

    next.run(request).await
}
