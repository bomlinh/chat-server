mod chat;

use std::net::TcpStream;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use crate::chat::protocol::{ADDR, format_message};
use crate::chat::networks::{rx_message};
fn main() {
    let mut client = TcpStream::connect(ADDR).expect("Couldn't connect to server.");
    client.set_nonblocking(true).expect("Couldn't set non-blocking.");

    println!("Connected to server.");

    let recv_client = client.try_clone().expect("Failed to clone client socket");

    // -- Add client ID --
    print!("Input your ID: ");
    io::stdout().flush().unwrap();  // force print out immediately

    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read line.");
    let name = name.trim().to_string();

    println!("Welcome {} join chat room! Let start your first message!", name);


    // Thread receive message
    thread::spawn(move || loop {
        if let Some(msg) = rx_message(&recv_client) {
            println!("[New message]: {}", msg);
        }
        thread::sleep(Duration::from_millis(100));
    });

    // Thread send message
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Couldn't read input.");
        let msg = input.trim();

        if msg == ":q" {break;}

        // -- Attach name within message --
        // Ex: "[Alice]: Hello"
        let formatted_msg = format!("[{}]: {}", name, msg);
        let msg_bytes = format_message(&formatted_msg);
        client.write_all(&msg_bytes).expect("Couldn't write.");
    }
}
