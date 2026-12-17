use minicbor::{Decoder, Encoder};
use uuid::Uuid;

const MAGIC: &[u8; 4] = b"RMT1";

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Advertisement {
    pub version: u8,
    pub device_id: Uuid,
    pub device_name: String,
    pub device_type: DeviceType,
    pub platform: Platform,
    pub implementation_version: String,
    pub connection_port: u16,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
#[repr(u8)]
pub enum DeviceType {
    Computer = 0x01,
    Phone = 0x02,
    Tablet = 0x03,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
#[repr(u8)]
pub enum Platform {
    Linux = 0x01,
    Windows = 0x02,
    Android = 0x03,
}

#[derive(Debug)]
pub enum DecodeError {
    Cbor(minicbor::decode::Error),
    WrongMapLength(Option<u64>),
    UnexpectedKey { expected: u8, found: u8 },
    InvalidDeviceType(u8),
    InvalidDeviceIdLength(usize),
    InvalidPlatform(u8),
    InvalidMagic,
    MissingPacketType,
    UnknownPacketType(u8),
    UnsupportedVersion(u8),
    InvalidPort,
    TrailingBytes,
    InvalidDiscoverPayload,
}

impl From<minicbor::decode::Error> for DecodeError {
    fn from(err: minicbor::decode::Error) -> Self {
        DecodeError::Cbor(err)
    }
}

impl Platform {
    pub fn from_byte(byte: u8) -> Option<Platform> {
        match byte {
            0x01 => Some(Platform::Linux),
            0x02 => Some(Platform::Windows),
            0x03 => Some(Platform::Android),
            _ => None,
        }
    }
}

impl DeviceType {
    pub fn from_byte(byte: u8) -> Option<DeviceType> {
        match byte {
            0x01 => Some(DeviceType::Computer),
            0x02 => Some(DeviceType::Phone),
            0x03 => Some(DeviceType::Tablet),
            _ => None,
        }
    }
}

impl Advertisement {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        let mut e = Encoder::new(&mut buf);
        e.map(7).unwrap();
        e.u8(1).unwrap();
        e.u8(self.version).unwrap();
        e.u8(2).unwrap();
        e.bytes(self.device_id.as_bytes()).unwrap();
        e.u8(3).unwrap();
        e.str(&self.device_name).unwrap();
        e.u8(4).unwrap();
        e.u8(self.device_type as u8).unwrap();
        e.u8(5).unwrap();
        e.u8(self.platform as u8).unwrap();
        e.u8(6).unwrap();
        e.str(&self.implementation_version).unwrap();
        e.u8(7).unwrap();
        e.u16(self.connection_port).unwrap();
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Advertisement, DecodeError> {
        let mut d = Decoder::new(data);
        let len = d.map()?;
        if len != Some(7) {
            return Err(DecodeError::WrongMapLength(len));
        }

        expect_key(&mut d, 1)?;
        let version = d.u8()?;

        if version != 1 {
            return Err(DecodeError::UnsupportedVersion(version));
        }

        expect_key(&mut d, 2)?;
        let raw = d.bytes()?;

        let arr: [u8; 16] = raw
            .try_into()
            .map_err(|_| DecodeError::InvalidDeviceIdLength(raw.len()))?;
        let device_id = Uuid::from_bytes(arr);

        expect_key(&mut d, 3)?;
        let device_name = d.str()?.to_string();

        expect_key(&mut d, 4)?;
        let device_type_byte = d.u8()?;
        let device_type = DeviceType::from_byte(device_type_byte)
            .ok_or(DecodeError::InvalidDeviceType(device_type_byte))?;

        expect_key(&mut d, 5)?;
        let platform_byte = d.u8()?;
        let platform = Platform::from_byte(platform_byte)
            .ok_or(DecodeError::InvalidPlatform(platform_byte))?;

        expect_key(&mut d, 6)?;
        let implementation_version = d.str()?.to_string();

        expect_key(&mut d, 7)?;
        let connection_port = d.u16()?;

        if connection_port == 0 {
            return Err(DecodeError::InvalidPort);
        }
        if d.position() != data.len() {
            return Err(DecodeError::TrailingBytes);
        }

        Ok(Advertisement {
            version,
            device_id,
            device_name,
            device_type,
            platform,
            implementation_version,
            connection_port,
        })
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Packet {
    Advertisement(Advertisement),
    Discover,
}

impl Packet {
    pub fn encode(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(MAGIC);
        match self {
            Packet::Advertisement(ad) => {
                buf.push(0x01);
                buf.extend_from_slice(&ad.encode());
            }
            Packet::Discover => {
                buf.push(0x02);
                buf.push(0xA0);
            }
        }
        buf
    }

    pub fn decode(data: &[u8]) -> Result<Packet, DecodeError> {
        let rest = data.strip_prefix(MAGIC).ok_or(DecodeError::InvalidMagic)?;
        let (packet_type, payload) = rest.split_first().ok_or(DecodeError::MissingPacketType)?;

        match *packet_type {
            0x01 => Ok(Packet::Advertisement(Advertisement::decode(payload)?)),
            0x02 if payload == [0xA0] => Ok(Packet::Discover),
            0x02 => Err(DecodeError::InvalidDiscoverPayload),
            other => Err(DecodeError::UnknownPacketType(other)),
        }
    }
}

fn expect_key(d: &mut Decoder<'_>, expected: u8) -> Result<(), DecodeError> {
    let key = d.u8()?;
    if key != expected {
        return Err(DecodeError::UnexpectedKey {
            expected,
            found: key,
        });
    }
    Ok(())
}

// TESTS

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_ad() -> Advertisement {
        Advertisement {
            version: 1,
            device_id: Uuid::from_bytes([0x01; 16]),
            device_name: "Test Device".to_string(),
            device_type: DeviceType::Computer,
            platform: Platform::Windows,
            implementation_version: "1.0.0".to_string(),
            connection_port: 8080,
        }
    }

    #[test]
    fn test_packet_encode_discover() {
        assert_eq!(Packet::Discover.encode(), b"RMT1\x02\xA0");
    }

    #[test]
    fn test_packet_roundtrip() {
        let ad = sample_ad();
        for packet in [Packet::Advertisement(ad), Packet::Discover] {
            assert_eq!(Packet::decode(&packet.encode()).unwrap(), packet);
        }
    }

    #[test]
    fn test_packet_decode_rejects_invalid() {
        assert!(matches!(
            Packet::decode(b"RM"),
            Err(DecodeError::InvalidMagic)
        ));
        assert!(matches!(
            Packet::decode(b"XXXX\x02\xA0"),
            Err(DecodeError::InvalidMagic)
        ));
        assert!(matches!(
            Packet::decode(b"RMT1"),
            Err(DecodeError::MissingPacketType)
        ));
        assert!(matches!(
            Packet::decode(b"RMT1\x09"),
            Err(DecodeError::UnknownPacketType(9))
        ));
    }

    #[test]
    fn test_device_type_from_byte() {
        assert_eq!(DeviceType::from_byte(0x01), Some(DeviceType::Computer));
        assert_eq!(DeviceType::from_byte(0x02), Some(DeviceType::Phone));
        assert_eq!(DeviceType::from_byte(0x03), Some(DeviceType::Tablet));
        assert_eq!(DeviceType::from_byte(0x04), None);
    }

    #[test]
    fn test_platform_from_byte() {
        assert_eq!(Platform::from_byte(0x01), Some(Platform::Linux));
        assert_eq!(Platform::from_byte(0x02), Some(Platform::Windows));
        assert_eq!(Platform::from_byte(0x03), Some(Platform::Android));
        assert_eq!(Platform::from_byte(0x04), None);
    }

    #[test]
    fn test_advertisement() {
        let ad = sample_ad();
        let bytes = ad.encode();

        assert_eq!(bytes[0], 0xA7);
        assert_eq!(bytes[1], 0x01);
        assert_eq!(bytes[2], 0x01);
        assert_eq!(bytes[3], 0x02);
        assert_eq!(bytes[4], 0x50);
        assert_eq!(&bytes[5..21], &[0x01; 16]);
        assert_eq!(bytes[21], 0x03);
        assert_eq!(bytes[22], 0x6B);
        assert_eq!(&bytes[23..34], b"Test Device");
        assert_eq!(bytes[34], 0x04);
        assert_eq!(bytes[35], 0x01);
        assert_eq!(bytes[36], 0x05);
        assert_eq!(bytes[37], 0x02);
        assert_eq!(bytes[38], 0x06);
        assert_eq!(bytes[39], 0x65);
        assert_eq!(&bytes[40..45], b"1.0.0");
        assert_eq!(bytes[45], 0x07);
        assert_eq!(bytes[46], 0x19);
        assert_eq!(bytes[47], 0x1F);
        assert_eq!(bytes[48], 0x90);
        assert_eq!(bytes.len(), 49);
    }

    #[test]
    fn test_decode_roundtrip() {
        let ad = sample_ad();
        let bytes = ad.encode();
        let decoded = Advertisement::decode(&bytes).unwrap();
        assert_eq!(decoded, ad);
    }

    #[test]
    fn test_decode_rejects_garbage() {
        assert!(Advertisement::decode(&[0x00]).is_err());
    }

    #[test]
    fn test_decode_rejects_wrong_key() {
        let ad = sample_ad();

        let mut bytes = ad.encode();
        bytes[1] = 9;
        let result = Advertisement::decode(&bytes);
        assert!(matches!(
            result,
            Err(DecodeError::UnexpectedKey {
                expected: 1,
                found: 9
            })
        ));
    }

    #[test]
    fn test_decode_rejects_invalid_values() {
        let bad_version = Advertisement {
            version: 2,
            ..sample_ad()
        };
        assert!(matches!(
            Advertisement::decode(&bad_version.encode()),
            Err(DecodeError::UnsupportedVersion(2))
        ));

        let bad_port = Advertisement {
            connection_port: 0,
            ..sample_ad()
        };
        assert!(matches!(
            Advertisement::decode(&bad_port.encode()),
            Err(DecodeError::InvalidPort)
        ));

        let mut bytes = sample_ad().encode();
        bytes.push(0x00);
        assert!(matches!(
            Advertisement::decode(&bytes),
            Err(DecodeError::TrailingBytes)
        ));
    }

    #[test]
    fn test_packet_decode_rejects_invalid_discover_payload() {
        for data in [&b"RMT1\x02"[..], b"RMT1\x02\xA0\x00"] {
            assert!(matches!(
                Packet::decode(data),
                Err(DecodeError::InvalidDiscoverPayload)
            ));
        }
    }
}
