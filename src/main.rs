#![allow(unused_imports)]
use std::net::TcpListener;
use std::io::Write;
use std::io::Read;
use std::thread;

fn main() {
    // You can use print statements as follows for debugging, they'll be visible when running tests.
    println!("Logs from your program will appear here!");

    
    let listener = TcpListener::bind("127.0.0.1:6379").unwrap();

    for stream in listener.incoming() {
        match stream {
            Ok(mut stream) => {
                thread::spawn(move || {
                    let mut buffer = [0; 512];
                loop {
                    let bytes_read = stream.read(&mut buffer).unwrap();
                    if bytes_read == 0 {
                        break;
                    }
                    let input = String::from_utf8_lossy(&buffer[..bytes_read]);
                    println!("received: {:?}", input);
                    
                    let parts: Vec<&str> = input.split("\r\n").collect();
                    let command = parts[2];
                    if command == "PING" {
                        stream.write_all(b"+PONG\r\n").unwrap();

                    }   else if command == "ECHO" {

                        let arg = parts[4];
                        let response = format!("${}\r\n{}\r\n", arg.len(), arg);
                        stream.write_all(response.as_bytes()).unwrap();

                    }


                }
                });
                
            }
            Err(e) => {
                println!("error: {}", e);
            }
        }
     }


}
