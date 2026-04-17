mod http;
mod payload;

use std::net::TcpListener;

use crate::config::{GREEN, PORT, RED, RESET};

pub fn run_parser() {
    let address = format!("127.0.0.1:{}", PORT);
    let listener = TcpListener::bind(&address).expect("Failed to bind to port");

    println!(
        "{}Listening for Competitive Companion on {}...{}",
        GREEN, address, RESET
    );

    let mut expected_problems = 1;
    let mut received_problems = 0;

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Some(problem_payload) = http::handle_http_connection(stream) {
                    received_problems += 1;

                    if let Some(batch) = &problem_payload.batch {
                        expected_problems = batch.size;
                    }

                    payload::process_payload(problem_payload, expected_problems > 1);

                    if received_problems >= expected_problems {
                        println!(
                            "{}Finished parsing batch/problem. Exiting listener.{}",
                            GREEN, RESET
                        );
                        break;
                    }
                }
            }
            Err(err) => eprintln!("{}Connection failed: {}{}", RED, err, RESET),
        }
    }
}
