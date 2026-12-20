use remote_core::discovery::{Advertisement, DeviceType, Packet, Platform};
use remote_core::identity::load_or_create_device_id;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

fn main() -> std::io::Result<()> {
    let home = std::env::var("HOME").expect("HOME no está definido");
    let id_path = PathBuf::from(home).join(".local/share/remote/device_id");
    let device_id = load_or_create_device_id(&id_path)?;
    println!("device_id: {device_id}");
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
    socket.set_broadcast(true)?;
    let packet = Packet::Advertisement(Advertisement {
        version: 1,
        device_id,
        device_name: "Onnyx".to_string(),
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
