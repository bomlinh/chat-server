mod chat;

use std::net::{TcpListener, SocketAddr, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use crate::chat::protocol::{ADDR, format_message};
use crate::chat::networks::{rx_message};
use std::io::Write;

fn main() {
    let server = TcpListener::bind(ADDR).expect("Couldn't bind to address");
    server.set_nonblocking(true).expect("Couldn't set non-blocking");

    let mut clients: Vec<(SocketAddr, TcpStream)> = vec![];
    let (tx, rx) = mpsc::channel::<(SocketAddr, String)>();

    println!("Server running on {}", ADDR);

    loop {
        // Accept new connection
        if let Ok((socket, addr)) = server.accept() {
            println!("New connection from {}", addr);
            let tx = tx.clone();
            let socket_clone = socket.try_clone().expect("Failed to clone socket");
            clients.push((addr, socket_clone));

            thread::spawn(move || loop {
                if let Some(msg) = rx_message(&socket) {
                    println!("Log Server (from {}): {}", addr, msg);
                    tx.send((addr, msg)).expect("Couldn't send");
                }
                thread::sleep(Duration::from_millis(100));
            });
        }
        // Broadcast message to clients
        if let Ok((sender_addr, msg)) = rx.try_recv() {
            let msg_bytes = format_message(&msg);

            clients = clients.into_iter().filter_map(|(client_addr, mut client)| {
               if client_addr != sender_addr {
                   client.write_all(&msg_bytes).map(|_| (client_addr, client)).ok()
               } else {
                   // No send message but still keep client in client list
                   Some((client_addr, client))
               }
            }).collect();
        }
        thread::sleep(Duration::from_millis(100));
    }
}
