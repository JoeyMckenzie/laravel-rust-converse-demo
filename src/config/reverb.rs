use laravel::config::Section;
use serde::Serialize;

/// Where browsers reach Reverb, shared with every page so Echo connects at runtime. These can differ
/// from `REVERB_HOST` and friends, which say where the app publishes, such as behind a proxy...
#[derive(Debug, Clone, Section, Serialize)]
pub struct BrowserReverb {
    #[env("VITE_REVERB_APP_KEY")]
    pub key: Option<String>,
    #[env("VITE_REVERB_HOST", default = "localhost")]
    pub host: String,
    #[env("VITE_REVERB_PORT", default = 8080)]
    pub port: u16,
    #[env("VITE_REVERB_SCHEME", default = "http")]
    pub scheme: String,
}
