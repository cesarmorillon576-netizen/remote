use super::Advertisement;
use std::collections::HashMap;
use std::net::IpAddr;
use std::time::{Duration, Instant};
use uuid::Uuid;

const DEVICE_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub struct Device {
    pub ad: Advertisement,
    pub ip: IpAddr,
    pub last_seen: Instant,
}

#[derive(Debug, Default)]
pub struct DeviceList {
    devices: HashMap<Uuid, Device>,
}

impl DeviceList {
    pub fn seen(&mut self, ad: Advertisement, ip: IpAddr, now: Instant) -> bool {
        let device = Device {
            ad,
            ip,
            last_seen: now,
        };
        self.devices.insert(device.ad.device_id, device).is_none()
    }

    pub fn remove_expired(&mut self, now: Instant) -> Vec<Device> {
        self.devices
            .extract_if(|_, device| now.duration_since(device.last_seen) >= DEVICE_TIMEOUT)
            .map(|(_, device)| device)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::discovery::{DeviceType, Platform};

    fn sample_ad() -> Advertisement {
        Advertisement {
            version: 1,
            device_id: Uuid::from_bytes([0x01; 16]),
            device_name: "Test Device".to_string(),
            device_type: DeviceType::Computer,
            platform: Platform::Linux,
            implementation_version: "1.0.0".to_string(),
            connection_port: 48622,
        }
    }

    #[test]
    fn test_device_list() {
        let mut list = DeviceList::default();
        let ip = IpAddr::from([192, 168, 1, 60]);
        let start = Instant::now();

        assert!(list.seen(sample_ad(), ip, start));
        assert!(!list.seen(sample_ad(), ip, start + Duration::from_secs(5)));

        assert!(
            list.remove_expired(start + Duration::from_secs(19))
                .is_empty()
        );
        assert_eq!(
            list.remove_expired(start + Duration::from_secs(20)).len(),
            1
        );
        assert!(list.seen(sample_ad(), ip, start + Duration::from_secs(21)));
    }
}
