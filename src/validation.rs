use axum::http::request::Parts;
use url::Url;

pub fn is_valid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 40 {
        return false;
    }

    if name == "hooks" {
        return false;
    }

    if name.starts_with('-') || name.ends_with('-') {
        return false;
    }

    for character in name.chars() {
        if !character.is_ascii_lowercase() && !character.is_ascii_digit() && character != '=' {
            return false;
        }
    }

    true
}

pub fn is_valid_github_url(input: &str) -> bool {
    let parsed = match Url::parse(input) {
        Ok(url) => url,
        Err(_) => return false,
    };

    if parsed.scheme() != "https" {
        return false;
    }

    if parsed.host_str() != Some("github.com") {
        return false;
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }

    if parsed.port().is_some() {
        return false;
    }

    if parsed.query().is_some() || parsed.fragment().is_some() {
        return false;
    }

    let segments: Vec<&str> = match parsed.path_segments() {
        Some(parts) => parts.collect(),
        None => return false,
    };

    segments.len() == 2 && !segments[0].is_empty() && !segments[1].is_empty()
}
