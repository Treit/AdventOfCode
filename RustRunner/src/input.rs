use std::fs;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};
use std::str::Lines;
use std::time::Duration;

use anyhow::{Context, Result, bail, ensure};
use chrono::{DateTime, TimeZone, Utc};
use reqwest::blocking::Client;
use reqwest::header::{COOKIE, HeaderValue};
use tempfile::NamedTempFile;

pub struct PuzzleInput {
    bytes: Vec<u8>,
}

impl PuzzleInput {
    pub fn new(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            bytes: bytes.into(),
        }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn text(&self) -> Result<&str> {
        std::str::from_utf8(&self.bytes).context("Puzzle input is not UTF-8.")
    }

    pub fn lines(&self) -> Result<Lines<'_>> {
        Ok(self.text()?.lines())
    }
}

pub struct InputProvider {
    directory: PathBuf,
    offline: bool,
}

impl InputProvider {
    pub fn new(directory: PathBuf, offline: bool) -> Self {
        Self { directory, offline }
    }

    pub fn default_directory() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("MultiYearRunner")
            .join("Inputs")
    }

    pub fn get(&self, year: u16, day: u8) -> Result<PuzzleInput> {
        ensure!((2015..=9999).contains(&year), "Year must be 2015..9999.");
        ensure!((1..=25).contains(&day), "Day must be 1..25.");

        let path = self
            .directory
            .join(year.to_string())
            .join(format!("day{day:02}.input.txt"));
        match fs::read(&path) {
            Ok(bytes) => return Ok(PuzzleInput::new(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| format!("Cannot read {}.", path.display()));
            }
        }

        ensure!(
            !self.offline,
            "Input is not cached at {} and --offline prevents downloading.",
            path.display()
        );
        ensure_released(year, day, Utc::now())?;

        let session = std::env::var("sessionId")
            .context("Input is not cached. Set the sessionId environment variable to your AoC session cookie.")?;
        ensure!(!session.trim().is_empty(), "The sessionId cookie is empty.");

        let url = format!("https://adventofcode.com/{year}/day/{day}/input");
        let bytes = download(&url, &session)?;
        store(&path, &bytes)?;

        fs::read(&path)
            .map(PuzzleInput::new)
            .with_context(|| format!("Cannot read cached input {}.", path.display()))
    }
}

fn ensure_released(year: u16, day: u8, now: DateTime<Utc>) -> Result<()> {
    let release = Utc
        .with_ymd_and_hms(i32::from(year), 12, u32::from(day), 5, 0, 0)
        .single()
        .context("Invalid puzzle release date.")?;
    ensure!(
        now >= release,
        "{year} day {day:02} is not released until {release}."
    );
    Ok(())
}

fn download(url: &str, session: &str) -> Result<Vec<u8>> {
    let mut cookie = HeaderValue::from_str(&format!("session={session}"))
        .map_err(|_| anyhow::anyhow!("The sessionId cookie contains invalid characters."))?;
    cookie.set_sensitive(true);

    let client = Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(30))
        .connect_timeout(Duration::from_secs(10))
        .user_agent("AdventOfCode-RustRunner (+https://github.com/Treit/AdventOfCode)")
        .build()
        .context("Cannot create the input HTTP client.")?;
    let response = client
        .get(url)
        .header(COOKIE, cookie)
        .send()
        .context("Cannot download puzzle input.")?;
    ensure!(
        response.status() == reqwest::StatusCode::OK,
        "Input download returned HTTP {}. Check the sessionId cookie and puzzle release date.",
        response.status().as_u16()
    );
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");
    ensure!(
        content_type
            .split(';')
            .next()
            .is_some_and(|value| value.trim().eq_ignore_ascii_case("text/plain")),
        "Input download did not return plain text. The response was not cached."
    );

    const MAX_INPUT_SIZE: u64 = 16 * 1024 * 1024;
    let mut bytes = Vec::new();
    response
        .take(MAX_INPUT_SIZE + 1)
        .read_to_end(&mut bytes)
        .context("Cannot read the input response.")?;
    ensure!(
        !bytes.is_empty(),
        "Input download returned an empty response."
    );
    ensure!(
        bytes.len() as u64 <= MAX_INPUT_SIZE,
        "Input download exceeded 16 MiB."
    );

    let start = String::from_utf8_lossy(&bytes[..bytes.len().min(256)]).to_ascii_lowercase();
    let start = start.trim_start();
    if start.starts_with("<!doctype html")
        || start.starts_with("<html")
        || start.contains("please log in")
    {
        bail!("Input download returned a login page or HTML. The response was not cached.");
    }

    Ok(bytes)
}

fn store(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path.parent().context("Input cache path has no parent.")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("Cannot create input cache {}.", parent.display()))?;
    let mut file =
        NamedTempFile::new_in(parent).context("Cannot create a temporary input file.")?;
    file.write_all(bytes)
        .context("Cannot write puzzle input.")?;
    match file.persist_noclobber(path) {
        Ok(_) => Ok(()),
        Err(error) if error.error.kind() == ErrorKind::AlreadyExists => Ok(()),
        Err(error) => {
            Err(error).with_context(|| format!("Cannot cache input at {}.", path.display()))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    #[test]
    fn cached_input_preserves_bytes_and_works_offline_before_release() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("9999").join("day01.input.txt");
        store(&path, b"one\r\ntwo\n").unwrap();
        let provider = InputProvider::new(directory.path().to_owned(), true);
        let input = provider.get(9999, 1).unwrap();
        assert_eq!(input.bytes(), b"one\r\ntwo\n");
        assert_eq!(input.text().unwrap(), "one\r\ntwo\n");
        assert_eq!(input.lines().unwrap().collect::<Vec<_>>(), ["one", "two"]);
        assert!(
            provider
                .get(9999, 2)
                .err()
                .unwrap()
                .to_string()
                .contains("offline")
        );

        store(&path, b"replacement").unwrap();
        assert_eq!(fs::read(path).unwrap(), b"one\r\ntwo\n");
    }

    #[test]
    fn release_guard_uses_midnight_eastern_in_december() {
        let before = Utc.with_ymd_and_hms(2026, 12, 1, 4, 59, 59).unwrap();
        let at_release = Utc.with_ymd_and_hms(2026, 12, 1, 5, 0, 0).unwrap();
        assert!(ensure_released(2026, 1, before).is_err());
        assert!(ensure_released(2026, 1, at_release).is_ok());
    }

    fn serve_response(
        status: &str,
        content_type: &str,
        body: &str,
    ) -> (String, thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/input", listener.local_addr().unwrap());
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let thread = thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            while !request.ends_with(b"\r\n\r\n") {
                let count = stream.read(&mut buffer).unwrap();
                assert_ne!(count, 0);
                request.extend_from_slice(&buffer[..count]);
            }
            stream.write_all(response.as_bytes()).unwrap();
            String::from_utf8(request).unwrap()
        });
        (url, thread)
    }

    #[test]
    fn download_sends_cookie_and_preserves_input() {
        for body in ["()())\r\n", "<<>><\n"] {
            let (url, server) = serve_response("200 OK", "text/plain; charset=utf-8", body);
            let bytes = download(&url, "test-cookie").unwrap();
            assert_eq!(bytes, body.as_bytes());
            let request = server.join().unwrap().to_ascii_lowercase();
            assert!(request.contains("cookie: session=test-cookie\r\n"));
            assert!(request.contains("user-agent: adventofcode-rustrunner"));
        }
    }

    #[test]
    fn download_rejects_http_errors_html_and_empty_responses() {
        for (status, content_type, body) in [
            ("403 Forbidden", "text/plain", "private response"),
            ("302 Found", "text/plain", "redirect"),
            ("200 OK", "text/html", "<html>log in</html>"),
            ("200 OK", "text/plain", "  <!DOCTYPE html>"),
            (
                "200 OK",
                "text/plain",
                "Please log in to get your puzzle input.",
            ),
            ("200 OK", "text/plain", ""),
        ] {
            let (url, server) = serve_response(status, content_type, body);
            let error = download(&url, "test-cookie").unwrap_err().to_string();
            assert!(!error.contains("test-cookie"));
            assert!(!error.contains("private response"));
            server.join().unwrap();
        }
    }
}
