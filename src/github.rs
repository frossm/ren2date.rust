use regex::RegexBuilder;

pub fn update_check(app: &str, debug: bool) -> String {
    let url = format!("https://api.github.com/repos/frossm/{app}/tags");

    if debug {
        eprintln!("DEBUG URL for UpdateCheck: {url}");
    }

    match fetch_latest_tag(&url, debug) {
        Ok(tag) => tag,
        Err(err) => {
            if debug {
                eprintln!("DEBUG UpdateCheck failed: {err:?}");
            }
            String::from("Unable to determine latest release")
        }
    }
}

// -------------------------------------------------------------------------------
/// Extract latest GitHub version for the Application
// -------------------------------------------------------------------------------
fn fetch_latest_tag(url: &str, debug: bool) -> Result<String, Box<dyn std::error::Error>> {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .build();
    let agent: ureq::Agent = config.into();

    let mut resp = agent
        .get(url)
        .header("User-Agent", env!("CARGO_PKG_NAME"))
        .call()?;

    let status = resp.status();

    if debug {
        eprintln!("DEBUG HTTP status: {status}");
        for name in [
            "x-ratelimit-limit",
            "x-ratelimit-remaining",
            "x-ratelimit-reset",
            "retry-after",
        ] {
            if let Some(val) = resp.headers().get(name) {
                eprintln!(
                    "DEBUG header {name}: {}",
                    val.to_str().unwrap_or("<non-utf8>")
                );
            }
        }
    }

    let body = resp.body_mut().read_to_string()?;

    if debug {
        let preview: String = body.chars().take(400).collect();
        eprintln!("DEBUG body preview: {preview}");
    }

    if !status.is_success() {
        return Err(format!("HTTP status {status}").into());
    }

    let re = RegexBuilder::new(r#"name.:\s*"(.*?)""#)
        .case_insensitive(true)
        .build()?;

    let caps = re.captures(&body).ok_or("No tag name matched")?;
    let tag = caps.get(1).ok_or("Missing capture group")?.as_str();

    Ok(tag.to_string())
}
