use laravel::inertia::{self, Page};
use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
#[serde(rename_all = "camelCase")]
pub struct WelcomeProps {
    pub laravel_version: &'static str,
}

pub async fn show() -> Page {
    inertia::render(
        "welcome",
        WelcomeProps {
            laravel_version: laravel::VERSION,
        },
    )
}
