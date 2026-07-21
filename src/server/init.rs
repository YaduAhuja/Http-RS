use std::io::{BufRead, Read, Write};
use std::io::{BufReader, BufWriter};
use std::net::{TcpListener, TcpStream};
use crate::server::templates::{DEFAULT_HTML, FORBIDDEN_HTML, NOT_FOUND_HTML, INTERNAL_SERVER_ERROR_HTML};
use crate::server::response::{HttpResponse, HttpSerializer, HttpStatusCode};

pub fn start_server(port: u16, max_payload_size: u64) {
    let server_socket =
        TcpListener::bind(format!("127.0.0.1:{}", port)).unwrap_or_else(|err| {
            eprintln!("Unable to start the server : {}", err);
            std::process::exit(1);
        });

    println!("Starting the server on port: {}", port);

    for stream in server_socket.incoming() {
        let Ok(stream) = stream else {
            eprintln!("Unable to connect to Stream : {}", stream.unwrap_err());
            continue;
        };

        println!("Accepted connection from : {:?}", stream.peer_addr());
        handle_connection(stream, max_payload_size);
    }
}

fn handle_connection(stream: TcpStream, max_payload_size: u64) {
    let buf_reader = BufReader::new(&stream).take(max_payload_size);
    let mut http_request: Vec<String> = Vec::new();

    for line in buf_reader.lines() {
        let Ok(line) = line else {
            eprintln!("Unable to read from stream : {:?}", line.unwrap_err());
            return;
        };

        if line.is_empty() {
            break;
        }

        http_request.push(line);
    }

    println!("Request : {:?}", http_request);

    let mut buf_writer = BufWriter::new(&stream);
    let response = get_response("/");
    buf_writer.write(HttpSerializer::serialize(&response).as_slice());
    buf_writer.flush();
}

fn get_response(name: &str) -> HttpResponse {
    match name {
        "/" => HttpResponse::new(HttpStatusCode::Ok, Vec::new(), DEFAULT_HTML.as_bytes().to_vec( )),
        "/forbidden" => HttpResponse::new(HttpStatusCode::Forbidden, Vec::new(), FORBIDDEN_HTML.as_bytes().to_vec()),
        "/error" => HttpResponse::new(HttpStatusCode::InternalServerError, Vec::new(), INTERNAL_SERVER_ERROR_HTML.as_bytes().to_vec()),
        _ => HttpResponse::new(HttpStatusCode::NotFound, Vec::new(), NOT_FOUND_HTML.as_bytes().to_vec())
    }
}