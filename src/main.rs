use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::{TcpListener, TcpStream};
use flate2::Compression;

const FILE_PATH: &str = "/tmp/data/codecrafters.io/http-server-tester";
const STATUS_OK: &str = "HTTP/1.1 200 OK";
const STATUS_CREATED: &str = "HTTP/1.1 201 Created";
const STATUS_NOT_FOUND: &str = "HTTP/1.1 404 Not Found";
const CONTENT_TYPE_TEXT: &str = "Content-Type: text/plain";
const CONTENT_TYPE_OCTET_STREAM: &str = "Content-Type: application/octet-stream";

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();
    // ThreadPool
    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                std::thread::spawn(move || {
                    println!("accepted new connection");
                    let _ = handle_request(&mut _stream);
                    println!("handled request");
                });
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_request(stream: &mut TcpStream) -> std::io::Result<()> {
    let request = parse_request(stream)?;
    let response: String;
    let lines = request.split("\r\n").collect::<Vec<&str>>();
    let request_line = lines[0];

    let request_method = request_line.split_whitespace().collect::<Vec<&str>>()[0];
    let request_target = request_line.split_whitespace().collect::<Vec<&str>>()[1];
    let request_body = lines.last().unwrap_or(&"").to_string();
    let encoding = lines
        .iter()
        .filter(|line| line.starts_with("Accept-Encoding:"))
        .map(|line| if line.len() > 0 {
            &line["Accept-Encoding:".len()..]
        } else {
            line
        })
        .next()
        .unwrap_or(&"")
        .split(", ")
        .filter(|s| s.contains("gzip"))
        .next()
        .unwrap_or(&"");

    match request_target {
        t if t == "/" => hello(stream)?,
        t if t.starts_with("/echo") => echo(stream, t, encoding)?,
        t if t.starts_with("/user-agent") => user_agent(stream, lines)?,
        t if t.starts_with("/files/") => handle_files(stream, t, request_method, &request_body)?,
        _ => not_found(stream)?,
    }

    Ok(())
}

fn parse_request(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut buffer = [0; 512];
    let bytes_read = stream.read(&mut buffer)?;
    Ok(String::from_utf8_lossy(&buffer[..bytes_read]).to_string())
}

fn hello(stream: &mut TcpStream) -> std::io::Result<()> {
    let response = format!(
        "{}\r\n\r\n",
        STATUS_OK
    );

    stream.write_all(response.as_bytes())
}

fn not_found(stream: &mut TcpStream) -> std::io::Result<()> {
    let response = format!(
        "{}\r\n\r\n",
        STATUS_NOT_FOUND
    );

    stream.write_all(response.as_bytes())
}

fn echo(stream: &mut TcpStream, t: &str, encoding: &str) -> std::io::Result<()> {
    let echo_content = &t["/echo/".len()..];

    match encoding {
        e if e.contains("gzip") => {
            println!("GZIP ENCODING");
            // Handle gzip encoding if needed
            // For now, we will just return the content as is
            use flate2::write::GzEncoder;
            let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
            encoder.write_all(echo_content.as_bytes())?;
            let echo_content = encoder.finish()?;
            // let echo_gzip = echo_content.iter().map(|s| s.to_string()).collect::<Vec<String>>().join(" ");
            // println!("echo_content: {:?}", echo_gzip.len());

            let response = format!(
                "{}\r\nContent-Encoding: gzip\r\n{}\r\nContent-Length: {}\r\n\r\n",
                STATUS_OK,
                CONTENT_TYPE_TEXT,
                echo_content.len(),
            );

            stream.write_all(response.as_bytes())?;
            stream.write_all(&echo_content)
        },
        _ => {
            let response = format!(
                "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                STATUS_OK,
                CONTENT_TYPE_TEXT,
                echo_content.len(),
                echo_content
            );

            stream.write_all(response.as_bytes())
        }
    }
}

fn user_agent(stream: &mut TcpStream, lines: Vec<&str>) -> std::io::Result<()> {
    let user_agent_line = lines
        .iter()
        .filter(|line| line.starts_with("User-Agent:"))
        .next()
        .unwrap_or(&"");
    let echo_content = &user_agent_line["User-Agent: ".len()..];
    let response = format!(
        "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
        STATUS_OK,
        CONTENT_TYPE_TEXT,
        echo_content.len(),
        echo_content
    );

    stream.write_all(response.as_bytes())
}

fn handle_files(stream: &mut TcpStream, t: &str, request_method: &str, request_body: &str) -> std::io::Result<()> {
    let file_name = &t["files/".len()..];

    match request_method {
        "GET" => {
            match std::fs::read_to_string(format!("{FILE_PATH}/{file_name}")) {
                Ok(content) => {
                    let response = format!(
                        "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                        STATUS_OK,
                        CONTENT_TYPE_OCTET_STREAM,
                        content.len(),
                        content
                    );

                    stream.write_all(response.as_bytes())
                },
                Err(e) => {
                    println!("Error reading file: {}", e);
                   not_found(stream)
                }
            }
        },
        "POST" => {
            println!("len {}{}", request_body.len(),request_body );
            match std::fs::write(format!("{FILE_PATH}/{file_name}"), &request_body) {
                Ok(_) => {
                    let response = format!(
                        "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                        STATUS_CREATED,
                        CONTENT_TYPE_OCTET_STREAM,
                        request_body.len(),
                        request_body
                    );

                    stream.write_all(response.as_bytes())
                },
                Err(e) => {
                    println!("Error writing file: {}", e);
                    not_found(stream)
                }
            }
        },
        _ => {
           not_found(stream)
        }
    }
}
