use std::io::Cursor;

use image::imageops::FilterType;
use image::{ImageFormat, ImageReader};

/// Validates an HTTP(S) URL and returns `(host, asset_filename)` for caching its site favicon.
pub fn favicon_asset_for_url(url: &str) -> Option<(String, String)> {
    let trimmed = url.trim();
    let lower = trimmed.to_ascii_lowercase();
    let rest = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))?;
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = authority.rsplit('@').next().unwrap_or("");
    let host = if host_port.starts_with('[') {
        host_port.split(']').next().unwrap_or("").trim_start_matches('[')
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    if host.is_empty()
        || host.len() > 128
        || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-')
        || !(host.contains('.') || host == "localhost")
    {
        return None;
    }

    let safe: String = host
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' })
        .collect();
    Some((host.to_string(), format!("appicon_web_{safe}.png")))
}

/// Downloads a site's favicon via Windows `curl.exe` and encodes it as a 96x96 PNG.
pub fn fetch_favicon_png(host: &str) -> Option<Vec<u8>> {
    if host.is_empty() || !host.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-') {
        return None;
    }
    let google_url = format!("https://www.google.com/s2/favicons?domain={host}&sz=128");
    let direct_ico = format!("https://{host}/favicon.ico");
    for candidate in [&google_url, &direct_ico] {
        if let Some(raw) = curl_fetch_bytes(candidate) {
            if let Some(png) = decode_and_resize_png(&raw) {
                return Some(png);
            }
        }
    }
    None
}

fn decode_and_resize_png(bytes: &[u8]) -> Option<Vec<u8>> {
    if bytes.is_empty() || bytes.len() > 2 * 1024 * 1024 {
        return None;
    }
    let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let img = reader.decode().ok()?;
    let resized = img.resize_exact(96, 96, FilterType::Lanczos3);
    let mut out = Cursor::new(Vec::new());
    resized.write_to(&mut out, ImageFormat::Png).ok()?;
    Some(out.into_inner())
}

#[cfg(windows)]
fn curl_fetch_bytes(url: &str) -> Option<Vec<u8>> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let out = Command::new("curl.exe")
        .args(["-fsSL", "--max-time", "5", url])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    out.status.success().then_some(out.stdout).filter(|b| !b.is_empty())
}

#[cfg(not(windows))]
fn curl_fetch_bytes(_url: &str) -> Option<Vec<u8>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_host_and_filename_for_valid_urls() {
        assert_eq!(
            favicon_asset_for_url("https://GitHub.com/omarbercor/OpenTouchBar?tab=1"),
            Some(("github.com".to_string(), "appicon_web_github_com.png".to_string()))
        );
        assert_eq!(
            favicon_asset_for_url("http://localhost:8080/dashboard"),
            Some(("localhost".to_string(), "appicon_web_localhost.png".to_string()))
        );
        assert!(favicon_asset_for_url("https://").is_none());
        assert!(favicon_asset_for_url("ftp://example.com").is_none());
        assert!(favicon_asset_for_url("https://not_a_host").is_none());
    }
}
