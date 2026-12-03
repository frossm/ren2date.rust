use regex::RegexBuilder;

pub fn updateCheck(app: &str, debug: bool) -> String {
    let url = format!("https://api.github.com/repos/frossm/{app}/tags");

    if debug {
        println!("URL for UpdateCheck: {url}");
    }

    match fetchLatestTag(&url) {
        Ok(tag) => tag,
        Err(err) => {
            if debug {
                eprintln!("UpdateCheck error: {err}");
            }
            String::from("Unable to determine latest release")
        }
    }
}

// -------------------------------------------------------------------------------
/// Extract latest GitHub version for the Application
// -------------------------------------------------------------------------------
fn fetchLatestTag(url: &str) -> Result<String, Box<dyn std::error::Error>> {
    let body = ureq::get(url)
        .header("User-Agent", env!("CARGO_PKG_NAME"))
        .call()?
        .into_body()
        .read_to_string()?;

    let re = RegexBuilder::new(r#"name.:\s*"(.*?)""#)
        .case_insensitive(true)
        .build()?;

    let caps = re.captures(&body).ok_or("No tag name matched")?;
    let tag = caps.get(1).ok_or("Missing capture group")?.as_str();

    Ok(tag.to_string())
}
