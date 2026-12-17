use remote_core::discovery::{Advertisement, DeviceType, Packet, Platform};
use std::net::{Ipv4Addr, UdpSocket};
use std::thread::sleep;
use std::time::Duration;
use uuid::Uuid;

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    let packet = Packet::Advertisement(Advertisement {
        version: 1,
        device_id: Uuid::new_v4(),
        device_name: "Mi compu".to_string(),
        device_type: DeviceType::Computer,
        platform: Platform::Linux,
        implementation_version: env!("CARGO_PKG_VERSION").to_string(),
        connection_port: 48622,
    });
    let bytes = packet.encode();

    loop {
        socket.send_to(&bytes, (Ipv4Addr::new(239, 255, 42, 21), 48621))?;
        socket.send_to(&bytes, (Ipv4Addr::new(192, 168, 1, 255), 48621))?;
        println!("Anuncio enviado");
        sleep(Duration::from_secs(5));
    }
}
