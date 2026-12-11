use crate::{write_verified_file, Error};
use std::io::{Seek, SeekFrom, Write};

const CIPHERTEXT: &[u8] = b"synthetic-encrypted-snapshot-bytes";

#[test]
fn rejects_modified_temporary_bytes_before_publication() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("modified.eyrax");
    let result = write_verified_file(&destination, CIPHERTEXT, |file| {
        file.rewind()?;
        file.write_all(b"X")?;
        Ok(())
    });
    assert!(
        matches!(result, Err(Error::Storage(error)) if error.kind() == std::io::ErrorKind::InvalidData)
    );
    assert!(!destination.exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn rejects_truncated_temporary_bytes_before_publication() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("truncated.eyrax");
    let result = write_verified_file(&destination, CIPHERTEXT, |file| {
        file.set_len(CIPHERTEXT.len() as u64 - 1)?;
        Ok(())
    });
    assert!(
        matches!(result, Err(Error::Storage(error)) if error.kind() == std::io::ErrorKind::InvalidData)
    );
    assert!(!destination.exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn rejects_appended_temporary_bytes_before_publication() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("appended.eyrax");
    let result = write_verified_file(&destination, CIPHERTEXT, |file| {
        file.seek(SeekFrom::End(0))?;
        file.write_all(b"X")?;
        Ok(())
    });
    assert!(
        matches!(result, Err(Error::Storage(error)) if error.kind() == std::io::ErrorKind::InvalidData)
    );
    assert!(!destination.exists());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn preserves_destination_created_during_verification() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("other-writer.eyrax");
    let other = b"another-complete-synthetic-snapshot";
    let result = write_verified_file(&destination, CIPHERTEXT, |_| {
        std::fs::write(&destination, other)?;
        Ok(())
    });
    assert!(
        matches!(result, Err(Error::Storage(error)) if error.kind() == std::io::ErrorKind::AlreadyExists)
    );
    assert_eq!(std::fs::read(&destination).unwrap(), other);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn destination_stays_absent_until_verification_accepts_complete_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("complete.eyrax");
    write_verified_file(&destination, CIPHERTEXT, |_| {
        assert!(!destination.exists());
        Ok(())
    })
    .unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), CIPHERTEXT);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}
