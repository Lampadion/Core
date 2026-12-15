// SPDX-FileCopyrightText: © 2026 Yalla Nkardaz
// SPDX-License-Identifier: MPL-2.0

use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread;

pub fn spawn(addr: &'static str, dev_root: PathBuf) {
	thread::spawn(move || {
		let listener = match TcpListener::bind(addr) {
			Ok(l) => l,
			Err(e) => {
				eprintln!("[dev-server] cannot bind {addr}: {e}");
				return;
			}
		};
		eprintln!(
			"[dev-server] serving {} at http://{addr}/",
			dev_root.display()
		);

		for stream in listener.incoming() {
			let Ok(stream) = stream else { continue };
			let root = dev_root.clone();
			thread::spawn(move || handle(stream, &root));
		}
	});
}

fn handle(mut stream: TcpStream, root: &Path) {
	let mut buf = [0u8; 4096];
	let Ok(n) = stream.read(&mut buf) else { return };
	if n == 0 {
		return;
	}
	let req = String::from_utf8_lossy(&buf[..n]);
	let Some(line) = req.lines().next() else {
		return;
	};
	let mut parts = line.split_whitespace();
	let (Some("GET"), Some(path), _) = (parts.next(), parts.next(), parts.next()) else {
		let _ = respond(&mut stream, 405, "Method Not Allowed", b"");
		return;
	};

	let rel = path.trim_start_matches('/');
	if rel.split('/').any(|seg| seg == "..") {
		let _ = respond(&mut stream, 400, "Bad Request", b"");
		return;
	}
	let full = root.join(rel);
	if !full.is_file() {
		let _ = respond(&mut stream, 404, "Not Found", b"");
		return;
	}
	let Ok(body) = fs::read(&full) else {
		let _ = respond(&mut stream, 500, "Internal Server Error", b"");
		return;
	};
	let mime = mime_for(rel);
	let _ = respond(&mut stream, 200, "OK", &body_with_mime(&body, mime));
}

fn respond(stream: &mut TcpStream, code: u16, reason: &str, body: &[u8]) -> std::io::Result<()> {
	let head = format!(
		"HTTP/1.1 {code} {reason}\r\n\
		 Content-Length: {}\r\n\
		 Access-Control-Allow-Origin: *\r\n\
		 Cache-Control: no-store\r\n\
		 Connection: close\r\n\
		 \r\n",
		body.len()
	);
	stream.write_all(head.as_bytes())?;
	stream.write_all(body)?;
	stream.flush()
}

fn body_with_mime<'a>(body: &'a [u8], _mime: &str) -> &'a [u8] {
	body
}

fn mime_for(path: &str) -> &'static str {
	if path.ends_with(".css") {
		"text/css; charset=utf-8"
	} else if path.ends_with(".svg") {
		"image/svg+xml"
	} else if path.ends_with(".ftl") || path.ends_with(".ron") {
		"text/plain; charset=utf-8"
	} else {
		"application/octet-stream"
	}
}
