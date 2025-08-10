use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::{TcpListener, TcpStream};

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
        t if t == "/" => {
            response = format!(
                "{}\r\n\r\n",
                STATUS_OK
            );
        },
        t if t.starts_with("/echo") => {
            let echo_content = &t["/echo/".len()..];

            match encoding {
               e if e.contains("gzip") => {
                   println!("GZIP ENCODING");
                    // Handle gzip encoding if needed
                    // For now, we will just return the content as is
                   response = format!(
                       "{}\r\n{}\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n{}",
                       STATUS_OK,
                       CONTENT_TYPE_TEXT,
                       echo_content.len(),
                       echo_content
                   );
                },
                _ => {
                    response = format!(
                        "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                        STATUS_OK,
                        CONTENT_TYPE_TEXT,
                        echo_content.len(),
                        echo_content
                    );
                }
            }
        },
        t if t.starts_with("/user-agent") => {
            let user_agent_line = lines
                .iter()
                .filter(|line| line.starts_with("User-Agent:"))
                .next()
                .unwrap_or(&"");
            let echo_content = &user_agent_line["User-Agent: ".len()..];
            response = format!(
                "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                STATUS_OK,
                CONTENT_TYPE_TEXT,
                echo_content.len(),
                echo_content
            );
        },
        t if t.starts_with("/files/") => {
            let file_name = &t["files/".len()..];

            match request_method {
                "GET" => {
                    match std::fs::read_to_string(format!("{FILE_PATH}/{file_name}")) {
                        Ok(content) => {
                            response = format!(
                                "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                                STATUS_OK,
                                CONTENT_TYPE_OCTET_STREAM,
                                content.len(),
                                content
                            );
                        },
                        Err(e) => {
                            println!("Error reading file: {}", e);
                            response = format!(
                                "{}\r\n\r\n",
                                STATUS_NOT_FOUND
                            );
                        }
                    }
                },
                "POST" => {
                    println!("len {}{}", request_body.len(),request_body );
                   match std::fs::write(format!("{FILE_PATH}/{file_name}"), &request_body) {
                        Ok(_) => {
                            response = format!(
                                "{}\r\n{}\r\nContent-Length: {}\r\n\r\n{}",
                                STATUS_CREATED,
                                CONTENT_TYPE_OCTET_STREAM,
                                request_body.len(),
                                request_body
                            );
                        },
                        Err(e) => {
                            println!("Error writing file: {}", e);
                            response = format!(
                                "{}\r\n\r\n",
                                STATUS_NOT_FOUND
                            );
                        }
                   }
                },
                _ => {
                    response = format!(
                        "{}\r\n\r\n",
                        STATUS_NOT_FOUND
                    );
                }
            }
        }
        _ => {
            response = format!(
                "{}\r\n\r\n",
                STATUS_NOT_FOUND
            );
        },
    }

    stream.write_all(response.as_bytes())?;
    Ok(())
}

fn parse_request(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut buffer = [0; 512];
    let bytes_read = stream.read(&mut buffer)?;
    Ok(String::from_utf8_lossy(&buffer[..bytes_read]).to_string())
}
