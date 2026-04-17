use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;

use crate::types::ProblemPayload;

pub fn handle_http_connection(mut stream: TcpStream) -> Option<ProblemPayload> {
    let mut reader = BufReader::new(&mut stream);
    let mut content_length = 0usize;

    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 {
            return None;
        }
        if line == "\r\n" {
            break;
        }
        if line.to_lowercase().starts_with("content-length:")
            && let Ok(len) = line.split(':').nth(1).unwrap_or("").trim().parse::<usize>()
        {
            content_length = len;
        }
    }

    if content_length == 0 {
        return None;
    }

    let mut body = vec![0; content_length];
    reader.read_exact(&mut body).ok()?;

    let response = "HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\n\r\n";
    let _ = stream.write_all(response.as_bytes());

    serde_json::from_slice(&body).ok()
}
