use remote_core::discovery::Packet;
use std::net::{Ipv4Addr, UdpSocket};

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 48621))?;
    socket.join_multicast_v4(&Ipv4Addr::new(239, 255, 42, 21), &Ipv4Addr::UNSPECIFIED)?;

    println!("Iniciando socket...");

    let mut buf = [0u8; 1500];
    loop {
        let (len, from) = socket.recv_from(&mut buf)?;
        match Packet::decode(&buf[..len]) {
            Ok(packet) => {
                println!("{from}: {packet:?}");
            }
            Err(e) => {
                eprintln!("Error {from} : {:?}", e);
            }
        }
    }
}
