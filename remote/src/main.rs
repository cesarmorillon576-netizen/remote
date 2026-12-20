use remote_core::discovery::{Advertisement, DeviceList, DeviceType, Packet, Platform};
use remote_core::identity::load_or_create_device_id;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const DISCOVERY_PORT: u16 = 47621;
const CONECTION_PORT: u16 = 47622;
const MULTICAST: Ipv4Addr = Ipv4Addr::new(239, 255, 42, 21);
const BROADCAST: Ipv4Addr = Ipv4Addr::new(192, 168, 1, 255);
const ANNOUNCE_EVERY: Duration = Duration::from_secs(5);

fn data_dir() -> PathBuf {
    match std::env::var_os("XDG_DATA_HOME") {
        Some(dir) if !dir.is_empty() => PathBuf::from(dir),
        _ => PathBuf::from(std::env::var_os("HOME").expect("HOME no está definido"))
            .join(".local/share"),
    }
    .join("remote")
}

fn device_name() -> String {
    std::fs::read_to_string("/etc/hostname")
        .ok()
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "remote".to_string())
}

fn main() -> std::io::Result<()> {
    let device_id = load_or_create_device_id(&data_dir().join("device_id"))?;
    let my_ad = Packet::Advertisement(Advertisement {
        version: 1,
        device_id,
        device_name: device_name(),
        device_type: DeviceType::Computer,
        platform: Platform::Linux,
        implementation_version: env!("CARGO_PKG_VERSION").to_string(),
        connection_port: CONECTION_PORT,
    })
    .encode();
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, DISCOVERY_PORT))?;
    socket.join_multicast_v4(&MULTICAST, &Ipv4Addr::UNSPECIFIED)?;
    socket.set_broadcast(true)?;
    socket.set_read_timeout(Some(Duration::from_secs(1)))?;

    let send = |bytes: &[u8], to: SocketAddr| {
        if let Err(e) = socket.send_to(bytes, to) {
            eprintln!("Error sending to {}: {}", to, e);
        }
    };

    let send_all = |bytes: &[u8]| {
        send(bytes, (MULTICAST, DISCOVERY_PORT).into());
        send(bytes, (BROADCAST, DISCOVERY_PORT).into());
    };

    println!("remoted {device_id}");
    send_all(&Packet::Discover.encode());
    send_all(&my_ad);
    let mut last_announce = Instant::now();

    let mut devices = DeviceList::default();
    let mut buf = [0u8; 1024];
    loop {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => match Packet::decode(&buf[..len]) {
                Ok(Packet::Advertisement(ad)) if ad.device_id == device_id => {}
                Ok(Packet::Advertisement(ad)) => {
                    let name = ad.device_name.clone();
                    if devices.seen(ad, from.ip(), Instant::now()) {
                        println!("+ {name:?} apareció ({})", from.ip());
                    }
                }
                Ok(Packet::Discover) => send(&my_ad, from),
                Err(e) => eprintln!("Error {from}: {e:?}"),
            },
            Err(e) if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(e) => return Err(e),
        }

        let now = Instant::now();
        if now.duration_since(last_announce) >= ANNOUNCE_EVERY {
            send_all(&my_ad);
            last_announce = now;
        }
        for device in devices.remove_expired(now) {
            println!("- {:?} se fue ({})", device.ad.device_name, device.ip);
        }
    }
}
