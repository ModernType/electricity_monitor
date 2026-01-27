use std::{io::Write, net::SocketAddrV4, str::FromStr};

use axum::{Router, http::Response};
use tokio::net::TcpListener;


#[tokio::main]
async fn main() {
    let mut buf = String::new();
    
    let addr = loop {
        let mut stdout = std::io::stdout().lock();
        _ = stdout.write_all(b"Enter IP-address to serve: ");
        stdout.flush().unwrap();
        drop(stdout);
        std::io::stdin().read_line(&mut buf).unwrap();
        match SocketAddrV4::from_str(buf.trim()) {
            Ok(addr) => break addr,
            Err(e) => println!("Invalid address: {}", e),
        }
    };

    let listener = TcpListener::bind(addr).await.unwrap();
    let router = Router::new()
    .route("/data", axum::routing::get(|| async {
        let data = tokio::fs::read_to_string("../ups_data.json").await.unwrap();
        Response::builder()
        .header("Access-Control-Allow-Origin", "*")
        .body(data)
        .unwrap()     
    }));

    println!("Starting serveing...");
    axum::serve(listener, router).await.unwrap();
}