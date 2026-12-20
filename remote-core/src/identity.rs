//! Persistent device identity (003-protocol 18, 20)

use std::fs;
use std::io;
use std::path::Path;
use uuid::Uuid;

pub fn load_or_create_device_id(path: &Path) -> io::Result<Uuid> {
    match fs::read_to_string(path) {
        Ok(contents) => Uuid::parse_str(contents.trim())
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let id = Uuid::new_v4();
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?;
            }
            fs::write(path, id.to_string())?;
            Ok(id)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_path() -> std::path::PathBuf {
        std::env::temp_dir()
            .join(format!("remote-test-{}", Uuid::new_v4()))
            .join("device_id")
    }

    #[test]
    fn creates_once_then_reuses() {
        let path = temp_path();
        let first = load_or_create_device_id(&path).unwrap();
        let second = load_or_create_device_id(&path).unwrap();
        assert_eq!(first, second);
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn corrupt_file_is_an_error_and_untouched() {
        let path = temp_path();
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "basura").unwrap();

        let err = load_or_create_device_id(&path).unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert_eq!(fs::read_to_string(&path).unwrap(), "basura");
        fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
