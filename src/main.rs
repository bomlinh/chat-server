mod chat;

use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use crate::chat::protocol::{ADDR, format_message};
use crate::chat::networks::{rx_message};
use std::io::Write;

fn main() {
    let server = TcpListener::bind(ADDR).expect("Couldn't bind to address");
    server.set_nonblocking(true).expect("Couldn't set non-blocking");

    let mut clients = vec![];
    let (tx, rx) = mpsc::channel::<String>();

    println!("Server running on {}", ADDR);

    loop {
        // Accept new connection
        if let Ok((socket, addr)) = server.accept() {
            println!("New connection from {}", addr);
            let tx = tx.clone();
            let socket_clone = socket.try_clone().expect("Failed to clone socket");
            clients.push(socket_clone);

            thread::spawn(move || loop {
                if let Some(msg) = rx_message(&socket) {
                    println!("{}: {}", addr, msg);
                    tx.send(msg).expect("Couldn't send");
                }
                thread::sleep(Duration::from_millis(100));
            });
        }
        // Broadcast message to clients
        if let Ok(msg) = rx.try_recv() {
            let msg_bytes = format_message(&msg);
            clients = clients.into_iter().filter_map(|mut client| {
                client.write_all(&msg_bytes).map(|_| client).ok()
            }).collect();
        }
        thread::sleep(Duration::from_millis(100));
    }
}
