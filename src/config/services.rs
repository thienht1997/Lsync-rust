use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Gate {
    #[env("GATE_PASSWORD", required)]
    pub password: String,
}

#[derive(Debug, Clone, Section)]
pub struct Legacy {
    #[env("LEGACY_APP_URL", default = "http://localhost:8000")]
    pub url: String,
}
