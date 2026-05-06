pub const ADDR: &str = "127.0.0.1:6000";
pub const MSG_SIZE: usize = 32;

pub fn format_message(msg: &str) -> Vec<u8> {
    let mut buff = msg.as_bytes().to_vec();
    buff.resize(MSG_SIZE, 0);
    buff
}