use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Mailpit {
    /// Mailpit's web and API address, which end-to-end tests read sent mail from.
    #[env("MAILPIT_URL", default = "http://127.0.0.1:8025")]
    pub url: String,
}
