use std::io::{Read, Write};
#[allow(unused_imports)]
use std::net::{TcpListener, TcpStream};

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    let listener = TcpListener::bind("127.0.0.1:4221").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut _stream) => {
                println!("accepted new connection");
                let _ = handle_request(&mut _stream);
                println!("handled request");
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
    }
}

fn handle_request(stream: &mut TcpStream) -> std::io::Result<()> {
    let request = parse_request(stream)?;

    let lines = request.split("\r\n").collect::<Vec<&str>>();
    let request_line = lines[0];

    let response = get_response(request_line);

    stream.write_all(response.as_bytes())?;
    Ok(())
}

fn parse_request(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut buffer = [0; 512];
    stream.read(&mut buffer)?;
    Ok(String::from_utf8_lossy(&buffer).to_string())
}

fn get_response(request_line: &str) -> String {
    println!("{}", request_line);

    let request_target = request_line.split_whitespace().collect::<Vec<&str>>()[1];
    if request_target == "/" {
        "HTTP/1.1 200 OK\r\n\r\n".to_string()
    } else {
        "HTTP/1.1 404 Not Found\r\n\r\n".to_string()
    }
}
