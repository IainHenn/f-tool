use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub database_url: String,
    pub http_bind: String,
}

impl Config {
    pub fn from_env() -> Self {
        let user = env_var("POSTGRES_USER", "postgres");
        let password = env_var("POSTGRES_PASSWORD", "postgres");
        let host = env_var("POSTGRES_HOST", "localhost");
        let port = env_var("POSTGRES_PORT", "5433");
        let database = env_var("POSTGRES_DB", "f_tool_dev");

        let database_url = env::var("DATABASE_URL").unwrap_or_else(|_| {
            format!("postgres://{user}:{password}@{host}:{port}/{database}")
        });

        let http_host = env_var("HTTP_HOST", "127.0.0.1");
        let http_port = env_var("HTTP_PORT", "8080");
        let http_bind = format!("{http_host}:{http_port}");

        Self {
            database_url,
            http_bind,
        }
    }
}

fn env_var(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_owned())
}