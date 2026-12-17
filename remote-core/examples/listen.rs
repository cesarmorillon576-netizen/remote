use remote_core::discovery::{DeviceList, Packet};
use std::io::ErrorKind;
use std::net::{Ipv4Addr, UdpSocket};
use std::time::{Duration, Instant};

fn main() -> std::io::Result<()> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 48621))?;
    socket.join_multicast_v4(&Ipv4Addr::new(239, 255, 42, 21), &Ipv4Addr::UNSPECIFIED)?;
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;
    println!("Escuchando...");

    let mut devices = DeviceList::default();
    let mut buf = [0u8; 1500];
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => match Packet::decode(&buf[..len]) {
                Ok(Packet::Advertisement(ad)) => {
                    let name = ad.device_name.clone();
                    if devices.seen(ad, from.ip(), Instant::now()) {
                        println!("+ {name:?} apareció ({})", from.ip());
                    }
                }
                Ok(Packet::Discover) => {}
                Err(e) => eprintln!("Error {from}: {e:?}"),
            },
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(e) => return Err(e),
        }

        for device in devices.remove_expired(Instant::now()) {
            println!("- {:?} se fue ({})", device.ad.device_name, device.ip);
        }
    }
}
