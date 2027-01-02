//! Synthetic Source License resolution — fetches the license text and its
//! official translations from the celestia-island/sysl repository at
//! build time, so wizards show the agreement in the user's language
//! without vendoring the translations. Requires the `online` feature.

use std::io::Read;
use std::time::Duration;

use crate::ShunError;

/// Default repository carrying the license and its translations.
pub const DEFAULT_REPO: &str = "celestia-island/sysl";
/// Default branch the license documents live on.
pub const DEFAULT_BRANCH: &str = "main";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// Maximum license document size accepted from GitHub raw (256 KiB).
const MAX_LICENSE_BYTES: u64 = 256 * 1024;

/// Maps a BCP-47-ish locale tag onto the sysl repo's i18n directory.
pub fn sysl_dir(locale: &str) -> Option<&'static str> {
    match locale {
        "zh-Hans" | "zh" | "zh-CN" => Some("zhs"),
        "zh-Hant" | "zh-TW" | "zh-HK" => Some("zht"),
        "ja" => Some("ja"),
        "ko" => Some("ko"),
        "fr" => Some("fr"),
        "ru" => Some("ru"),
        "es" => Some("es"),
        "de" => Some("de"),
        "pt" => Some("pt"),
        "ar" => Some("ar"),
        _ => None,
    }
}

fn validate_segment<'a>(label: &str, value: &'a str) -> Result<&'a str, ShunError> {
    let valid = !value.is_empty()
        && value != "."
        && value != ".."
        && !value.contains(['/', '\\', '?', '#', '%'])
        && !value.chars().any(|c| c.is_whitespace() || c.is_control());
    if !valid {
        return Err(ShunError::Config(format!("invalid SySL {label} `{value}`")));
    }
    Ok(value)
}

fn raw_url_from(base: &str, repo: &str, branch: &str, path: &str) -> Result<String, ShunError> {
    let base = base.trim_end_matches('/');
    if !(base.starts_with("https://") || base.starts_with("http://")) || base.len() <= 8 {
        return Err(ShunError::Config(format!("invalid SySL base URL `{base}`")));
    }
    let repo = repo.trim();
    let mut parts = repo.split('/');
    let owner = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");
    if owner.is_empty()
        || name.is_empty()
        || parts.next().is_some()
        || validate_segment("repository owner", owner).is_err()
        || validate_segment("repository name", name).is_err()
    {
        return Err(ShunError::Config(format!(
            "invalid SySL repository `{repo}` (expected owner/repo)"
        )));
    }
    let branch = validate_segment("branch", branch)?;
    let path = path.trim_start_matches('/');
    for segment in path.split('/') {
        validate_segment("path", segment)?;
    }
    Ok(format!("{base}/{repo}/{branch}/{path}"))
}

fn fetch_text(url: &str) -> Result<String, ShunError> {
    let response = ureq::AgentBuilder::new()
        .timeout_connect(CONNECT_TIMEOUT)
        .timeout(REQUEST_TIMEOUT)
        .build()
        .get(url)
        .call()
        .map_err(|e| ShunError::Config(format!("license fetch `{url}`: {e}")))?;
    if response.status() != 200 {
        return Err(ShunError::Config(format!(
            "license fetch `{url}`: unexpected status {}",
            response.status()
        )));
    }
    let mut body = Vec::new();
    response
        .into_reader()
        .take(MAX_LICENSE_BYTES + 1)
        .read_to_end(&mut body)
        .map_err(|e| ShunError::Config(format!("license read `{url}`: {e}")))?;
    if body.len() as u64 > MAX_LICENSE_BYTES {
        return Err(ShunError::Config(format!(
            "license read `{url}`: response exceeds {MAX_LICENSE_BYTES} bytes"
        )));
    }
    String::from_utf8(body).map_err(|e| ShunError::Config(format!("license read `{url}`: {e}")))
}

/// Fetches the license text for one locale — `"en"` (the default) reads
/// the root document; anything else resolves through [`sysl_dir`].
pub fn fetch_locale(repo: &str, branch: &str, locale: &str) -> Result<String, ShunError> {
    let path = locale_path(locale)?;
    let url = raw_url_from("https://raw.githubusercontent.com", repo, branch, &path)?;
    fetch_text(&url)
}

fn locale_path(locale: &str) -> Result<String, ShunError> {
    match locale {
        "en" => Ok("LICENSE.txt".to_string()),
        other => {
            let dir = sysl_dir(other).ok_or_else(|| {
                ShunError::Config(format!("no SySL translation for locale `{other}`"))
            })?;
            Ok(format!("i18n/{dir}/LICENSE.txt"))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    #[test]
    fn sysl_dir_maps_known_locales_and_rejects_unknown() {
        assert_eq!(sysl_dir("zh"), Some("zhs"));
        assert_eq!(sysl_dir("zh-CN"), Some("zhs"));
        assert_eq!(sysl_dir("zh-Hans"), Some("zhs"));
        assert_eq!(sysl_dir("zh-TW"), Some("zht"));
        assert_eq!(sysl_dir("zh-HK"), Some("zht"));
        assert_eq!(sysl_dir("zh-Hant"), Some("zht"));
        for (locale, expected) in [
            ("ja", Some("ja")),
            ("ko", Some("ko")),
            ("fr", Some("fr")),
            ("ru", Some("ru")),
            ("es", Some("es")),
            ("de", Some("de")),
            ("pt", Some("pt")),
            ("ar", Some("ar")),
            ("en", None),
            ("zh-SG", None),
            ("", None),
        ] {
            assert_eq!(sysl_dir(locale), expected, "locale={locale:?}");
        }
    }

    #[test]
    fn raw_url_rejects_malformed_repo_branch_and_traversal() {
        assert_eq!(
            raw_url_from(
                "https://raw.githubusercontent.com/",
                DEFAULT_REPO,
                DEFAULT_BRANCH,
                "i18n/zhs/LICENSE.txt"
            )
            .unwrap(),
            "https://raw.githubusercontent.com/celestia-island/sysl/main/i18n/zhs/LICENSE.txt"
        );

        for bad_repo in [
            "",
            "sysl",
            "a/b/c",
            "../evil",
            "owner/..",
            "owner/repo?x=1",
            "owner/repo#frag",
            "owner/repo name",
        ] {
            assert!(
                raw_url_from(
                    "https://raw.githubusercontent.com",
                    bad_repo,
                    "main",
                    "LICENSE.txt"
                )
                .is_err(),
                "expected bad repo {bad_repo:?} to fail"
            );
        }

        for bad_branch in [
            "",
            "..",
            ".",
            "main/evil",
            "main?x=1",
            "main branch",
            "main\\x",
        ] {
            assert!(
                raw_url_from(
                    "https://raw.githubusercontent.com",
                    DEFAULT_REPO,
                    bad_branch,
                    "LICENSE.txt"
                )
                .is_err(),
                "expected bad branch {bad_branch:?} to fail"
            );
        }
    }

    #[test]
    fn locale_path_resolves_english_and_rejects_unsupported() {
        assert_eq!(locale_path("en").unwrap(), "LICENSE.txt");
        assert_eq!(locale_path("zh-Hans").unwrap(), "i18n/zhs/LICENSE.txt");
        assert!(locale_path("xx-Unknown").is_err());
    }

    #[test]
    fn fetch_text_enforces_status_size_and_utf8() {
        fn serve_once(status: u16, body: Vec<u8>) -> String {
            let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().unwrap();
                let mut req = Vec::new();
                let mut buf = [0u8; 1024];
                loop {
                    let n = stream.read(&mut buf).unwrap();
                    if n == 0 {
                        break;
                    }
                    req.extend_from_slice(&buf[..n]);
                    if req.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                let header = format!(
                    "HTTP/1.1 {status} Reason\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(header.as_bytes());
                let _ = stream.write_all(&body);
            });
            format!("http://127.0.0.1:{port}/LICENSE.txt")
        }

        let ok_url = serve_once(200, b"Synthetic Source License\n".to_vec());
        assert_eq!(fetch_text(&ok_url).unwrap(), "Synthetic Source License\n");

        let err_status = serve_once(404, b"not found".to_vec());
        assert!(fetch_text(&err_status).is_err());

        let bad_utf8 = serve_once(200, vec![0xff, 0xfe, 0xfd]);
        assert!(fetch_text(&bad_utf8).is_err());

        let oversized = serve_once(200, vec![b'a'; (MAX_LICENSE_BYTES as usize) + 1]);
        assert!(fetch_text(&oversized).is_err());
    }

    #[test]
    fn fetch_locale_rejects_invalid_inputs_before_network() {
        assert!(fetch_locale("../evil", "main", "en").is_err());
        assert!(fetch_locale(DEFAULT_REPO, "../main", "en").is_err());
        assert!(fetch_locale(DEFAULT_REPO, DEFAULT_BRANCH, "invalid-locale").is_err());
    }
}
