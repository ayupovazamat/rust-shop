use laravel::config;
use laravel::config::cors::{Allowed, Cors};
use laravel::http::header::HeaderName;
use laravel::time::ToSpan;

#[config::section]
fn cors() -> Cors {
    let origins_str = std::env::var("CORS_ALLOWED_ORIGINS")
        .unwrap_or_else(|_| "http://test.rustshop.ru:5173,http://localhost:5173".to_string());
    
    let origins: Vec<String> = origins_str
        .split(',')
        .map(|s| s.trim().to_string())
        .collect();

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: vec![
            HeaderName::from_static("set-cookie"),
            HeaderName::from_static("content-type"),
            HeaderName::from_static("authorization"),
        ],
        max_age: Some(3600.seconds().into()),
        credentials: true,
    }
}