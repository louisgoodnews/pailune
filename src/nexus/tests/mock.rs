//! A local mock of the Nexus API and CDN, and the archive it serves.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

/// A zip archive with one ASI plugin.
pub(super) fn mod_archive() -> Vec<u8> {
    let mut buf = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut buf);
    zip.start_file(
        "Test Mod/plugin.asi",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    zip.write_all(b"asi bytes").unwrap();
    zip.finish().unwrap();
    buf.into_inner()
}

/// Serves canned answers until the test ends; returns the API root and
/// the number of download (CDN) requests served.
pub(super) fn mock_api(archive: Vec<u8>) -> (String, Arc<std::sync::atomic::AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let root = format!("http://{}", listener.local_addr().unwrap());
    let cdn = format!("{root}/cdn/test.zip");
    let md5: String = {
        use md5::Digest;
        md5::Md5::digest(&archive)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect()
    };
    let md5_path = format!("/v1/games/crimsondesert/mods/md5_search/{md5}.json");
    let cdn_hits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let served = Arc::clone(&cdn_hits);
    std::thread::spawn(move || {
        listener
            .incoming()
            .filter_map(|s| s.ok())
            .for_each(|stream| answer(stream, &archive, &cdn, &md5_path, &cdn_hits));
    });
    (root, served)
}

/// Answers one request on a connection: the CDN file, or a canned API reply.
fn answer(
    mut stream: TcpStream,
    archive: &[u8],
    cdn: &str,
    md5_path: &str,
    cdn_hits: &std::sync::atomic::AtomicUsize,
) {
    let size = archive.len();
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut request = String::new();
    reader.read_line(&mut request).unwrap_or_default();
    // Drain the headers (and fail requests without an API key).
    let headers: Vec<String> = std::iter::from_fn(|| {
        let mut line = String::new();
        reader
            .read_line(&mut line)
            .ok()
            .filter(|_| line.trim() != "")
            .map(|_| line.to_lowercase())
    })
    .collect();
    let keyed = headers.iter().any(|h| h.starts_with("apikey: secret"));
    let path = request
        .split_whitespace()
        .nth(1)
        .unwrap_or_default()
        .to_string();
    let range: Option<usize> = headers
        .iter()
        .find_map(|h| h.strip_prefix("range: bytes="))
        .and_then(|r| r.trim().trim_end_matches('-').parse().ok());
    // The first download breaks off halfway; a resumed one gets the rest.
    if path == "/cdn/test.zip" {
        let first = cdn_hits.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
        let (status, body) = match (first, range) {
            (true, _) => ("200 OK", &archive[..size / 2]),
            (false, Some(from)) => ("206 Partial Content", &archive[from..]),
            (false, None) => ("200 OK", archive),
        };
        let declared = if first { size } else { body.len() };
        let head =
            format!("HTTP/1.1 {status}\r\nContent-Length: {declared}\r\nConnection: close\r\n\r\n");
        let _ = stream
            .write_all(head.as_bytes())
            .and_then(|()| stream.write_all(body));
        return;
    }
    let (status, body): (&str, Vec<u8>) = match path.as_str() {
        _ if path.starts_with("/v1") && !keyed => ("401 Unauthorized", b"{}".to_vec()),
        "/v1/games/crimsondesert/mods/5.json" => ("200 OK", br#"{"mod_id":5,"name":"Test Mod","version":"1.0"}"#.to_vec()),
        "/v1/games/crimsondesert/mods/5/files.json" => ("200 OK", format!(
            r#"{{"files":[{{"file_id":50,"name":"Main","version":"1.0","file_name":"test.zip","size_kb":1,"size_in_bytes":{size}}}],
               "file_updates":[{{"old_file_id":50,"new_file_id":51,"new_file_name":"test-1.1.zip"}}]}}"#
        ).into_bytes()),
        "/v1/games/crimsondesert/mods/5/files/50/download_link.json" => ("200 OK", format!(r#"[{{"short_name":"local","URI":"{cdn}"}}]"#).into_bytes()),
        p if p == md5_path => ("200 OK", br#"[{"mod":{"mod_id":5},"file_details":{"file_id":50}}]"#.to_vec()),
        _ => ("404 Not Found", b"{}".to_vec()),
    };
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\nX-RL-Hourly-Remaining: 77\r\nX-RL-Daily-Remaining: 7777\r\n\r\n",
        body.len()
    );
    let _ = stream
        .write_all(head.as_bytes())
        .and_then(|()| stream.write_all(&body));
    let _ = reader.read(&mut [0u8; 0]);
}
