use std::collections::HashMap;
use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use flate2::Compression;

const FILE_PATH: &str = "/tmp/data/codecrafters.io/http-server-tester";
const STATUS_OK: &str = "HTTP/1.1 200 OK";
const STATUS_CREATED: &str = "HTTP/1.1 201 Created";
const STATUS_NOT_FOUND: &str = "HTTP/1.1 404 Not Found";
const CONTENT_TYPE_TEXT: &str = "text/plain";
const CONTENT_TYPE_OCTET_STREAM: &str = "application/octet-stream";

#[derive(Debug)]
struct Request {
    method: String,
    target: String,
    version: String,
    headers: HashMap<String, String>,
    body: String,
    encoding: String,
}

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                std::thread::spawn(move || {
                    println!("accepted new connection");
                    let _ = handle_connection(&mut _stream);
                    println!("handled connection");
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_connection(stream: &mut TcpStream) -> std::io::Result<()> {
    loop {
        let request = parse_request(stream)?;

        match &request.target {
            t if t == "/" => hello(stream, &request)?,
            t if t.starts_with("/echo") => echo(stream, &request)?,
            t if t.starts_with("/user-agent") => user_agent(stream, &request)?,
            t if t.starts_with("/files") => handle_files(stream, &request)?,
            _ => not_found(stream, &request)?,
        }

        if request.headers.contains_key("Connection") && request.headers["Connection"] == "close" {
            println!("Connection closed by client");
            break;
        }
    }
    Ok(())
}

fn parse_request(stream: &mut TcpStream) -> std::io::Result<Request> {
    let mut buffer = [0; 512];
    let bytes_read = stream.read(&mut buffer)?;
    let lines = String::from_utf8_lossy(&buffer[..bytes_read]).to_string().split("\r\n").map(|s| s.to_string()).collect::<Vec<String>>();
    let request_line = &lines[0];

    let request_vec = request_line.split_whitespace().collect::<Vec<&str>>();
    let request_method = if !request_vec.is_empty() { request_vec[0] } else { "" };
    let request_target = if !request_vec.is_empty() { request_vec[1] } else { "" };
    let request_body = lines.last().unwrap_or(&"".to_string()).to_string();

    Ok(Request {
        method: request_method.to_string(),
        target: request_target.to_string(),
        version: "HTTP/1.1".to_string(), // Assuming HTTP/1.1 for simplicity
        headers: lines.iter()
            .filter(|line| line.contains(":"))
            .map(|line| {
                let parts: Vec<&str> = line.splitn(2, ": ").collect();
                (parts[0].to_string(), parts.get(1).unwrap_or(&"").to_string())
            })
            .collect(),
        body: request_body,
        encoding: lines.iter()
            .filter(|line| line.starts_with("Accept-Encoding:"))
            .map(|line| if line.len() > 0 {
                &line["Accept-Encoding:".len()..]
            } else {
                line
            })
            .next()
            .unwrap_or(&"")
            .to_string(),
    })
}

fn hello(stream: &mut TcpStream, request: &Request) -> std::io::Result<()> {
    let response = build_response(request, STATUS_OK, &HashMap::new(), None);

    stream.write_all(response.as_bytes())
}

fn not_found(stream: &mut TcpStream, request: &Request) -> std::io::Result<()> {
    let response = build_response(request, STATUS_NOT_FOUND, &HashMap::new(), None);

    stream.write_all(response.as_bytes())
}

fn echo(stream: &mut TcpStream, request: &Request) -> std::io::Result<()> {
    let echo_content = &request.target["/echo/".len()..];

    match &request.encoding {
        e if e.contains("gzip") => {
            use flate2::write::GzEncoder;
            let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(echo_content.as_bytes())?;
            let echo_content = encoder.finish()?;

            let mut headers = HashMap::new();
            headers.insert("Content-Type".to_string(), CONTENT_TYPE_TEXT.to_string());
            headers.insert("Content-Encoding".to_string(), "gzip".to_string());
            headers.insert("Content-Length".to_string(), format!("{}", echo_content.len()).to_string());

            let response = build_response(request, STATUS_OK, &headers, None);

            stream.write_all(response.as_bytes())?;
            stream.write_all(&echo_content)
        },
        _ => {
            let mut headers = HashMap::new();
            headers.insert("Content-Type".to_string(), CONTENT_TYPE_TEXT.to_string());
            headers.insert("Content-Length".to_string(), format!("{}", echo_content.len()).to_string());

            let response = build_response(request, STATUS_OK, &headers, Some(&echo_content.to_string()));

            stream.write_all(response.as_bytes())
        }
    }
}

fn user_agent(stream: &mut TcpStream, request: &Request) -> std::io::Result<()> {
    let mut headers = HashMap::new();
    headers.insert("Content-Type".to_string(), CONTENT_TYPE_TEXT.to_string());
    headers.insert("Content-Encoding".to_string(), "gzip".to_string());
    headers.insert("Content-Length".to_string(), format!("{}", &request.headers["User-Agent"].len()).to_string());

    let response = build_response(request, STATUS_OK, &headers, Some(&request.headers["User-Agent"]));

    stream.write_all(response.as_bytes())
}

fn handle_files(stream: &mut TcpStream, request: &Request) -> std::io::Result<()> {
    let file_name = &request.target["files/".len()..];

    match request.method.as_str() {
        "GET" => {
            match std::fs::read_to_string(format!("{FILE_PATH}/{file_name}")) {
                Ok(content) => {
                    let mut headers = HashMap::new();
                    headers.insert("Content-Type".to_string(), CONTENT_TYPE_OCTET_STREAM.to_string());
                    headers.insert("Content-Length".to_string(), format!("{}", content.len()).to_string());

                    let response = build_response(request, STATUS_OK, &headers, Some(&content));

                    stream.write_all(response.as_bytes())
                },
                Err(e) => {
                    println!("Error reading file: {}", e);
                   not_found(stream, &request)
                }
            }
        },
        "POST" => {
            println!("len {}{}", request.body.len(),request.body );
            match std::fs::write(format!("{FILE_PATH}/{file_name}"), &request.body) {
                Ok(_) => {
                    let mut headers = HashMap::new();
                    headers.insert("Content-Type".to_string(), CONTENT_TYPE_OCTET_STREAM.to_string());
                    headers.insert("Content-Length".to_string(), format!("{}", &request.body.len()).to_string());

                    let response = build_response(request, STATUS_CREATED, &headers, Some(&request.body));

                    stream.write_all(response.as_bytes())
                },
                Err(e) => {
                    println!("Error writing file: {}", e);
                    not_found(stream, &request)
                }
            }
        },
        _ => {
           not_found(stream, &request)
        }
    }
}

fn build_response(request: &Request, status: &str, headers: &HashMap<String, String>, body: Option<&String> ) -> String {
    let mut response = format!("{}\r\n", status);
    for (key, value) in headers {
        response.push_str(&format!("{}: {}\r\n", key, value));
    }
    if request.headers.contains_key("Connection") && request.headers["Connection"] == "close" {
        response.push_str("Connection: close\r\n");
    } else {
        response.push_str("Connection: keep-alive\r\n");
    }
    match body {
        Some(b) => {
            response.push_str(&format!("Content-Length: {}\r\n\r\n{}", b.len(), b));
        },
        None => {
            response.push_str("Content-Length: 0\r\n\r\n");
        }
    }
    response
}
