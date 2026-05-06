use std::net::TcpStream;
use std::io::{self, Write, ErrorKind, Read};
use crate::chat::protocol::MSG_SIZE;

pub fn tx_message(mut socket: &TcpStream, msg: Vec<u8>) -> bool {
    socket.write_all(&msg).is_ok()
}

pub fn rx_message(mut socket: &TcpStream) -> Option<String> {
    let mut buff = vec![0; MSG_SIZE];
    match socket.read_exact(&mut buff) {
        Ok(_) => {
            let msg = buff.into_iter()
                .take_while(|&x| x != 0)
                .collect::<Vec<_>>();
            String::from_utf8(msg).ok()
        },
        Err(ref e) if e.kind() == ErrorKind::WouldBlock => None,
        _ => None,
    }
}