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

const CRASH_TEST_MASTER: &[u8] = b"public-storage-crash-test-only";

struct OwnedCrashWriter(std::process::Child);

impl Drop for OwnedCrashWriter {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "subprocess fixture, exercised by the two writer termination tests"]
fn crash_writer_subprocess() {
    use std::io::Read;
    let root = std::path::PathBuf::from(std::env::var_os("EYRAX_CRASH_TEST_ROOT").unwrap());
    let stage = std::env::var("EYRAX_CRASH_TEST_STAGE").unwrap();
    assert!(root.is_absolute() && matches!(stage.as_str(), "before" | "after"));
    let bytes = std::fs::read(root.join("prepared.eyrax")).unwrap();
    let pause = || {
        println!("EYRAX_CRASH_WRITER_READY");
        std::io::stdout().flush().unwrap();
        std::io::stdin().read_exact(&mut [0]).unwrap();
        panic!("parent must terminate its own child before releasing the pipe");
    };
    write_verified_file(&root.join("candidate.eyrax"), &bytes, |_| {
        if stage == "before" {
            pause();
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(stage, "after");
    pause();
}

fn terminate_writer_at(stage: &str) {
    use std::{io::BufRead, process::Stdio, time::Duration};
    let dir = tempfile::Builder::new()
        .prefix("eyrax-crash-")
        .tempdir()
        .unwrap();
    let mut vault = crate::Vault::demo(CRASH_TEST_MASTER).unwrap();
    let previous_bytes = vault.encrypted_snapshot().unwrap();
    let previous = dir.path().join("previous.eyrax");
    let candidate = dir.path().join("candidate.eyrax");
    std::fs::write(&previous, &previous_bytes).unwrap();
    let proposal = vault.propose(["ficticia", "local", "prueba"]).unwrap();
    vault.confirm(proposal).unwrap();
    let expected_password = vault.current_password().to_owned();
    let bytes = vault.encrypted_snapshot().unwrap();
    assert_ne!(previous_bytes, bytes);
    std::fs::write(dir.path().join("prepared.eyrax"), &bytes).unwrap();
    let mut writer = OwnedCrashWriter(
        std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "storage_tests::crash_writer_subprocess",
                "--ignored",
                "--nocapture",
                "--test-threads=1",
            ])
            .env("EYRAX_CRASH_TEST_ROOT", dir.path())
            .env("EYRAX_CRASH_TEST_STAGE", stage)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    let stdout = writer.0.stdout.take().unwrap();
    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel(1);
    let reader = std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout).lines() {
            if line.unwrap().contains("EYRAX_CRASH_WRITER_READY") {
                let _ = ready_tx.send(());
                break;
            }
        }
    });
    ready_rx.recv_timeout(Duration::from_secs(20)).unwrap();
    assert_eq!(candidate.exists(), stage == "after");
    writer.0.kill().unwrap();
    assert!(!writer.0.wait().unwrap().success());
    reader.join().unwrap();
    assert_eq!(std::fs::read(&previous).unwrap(), previous_bytes);
    assert_eq!(
        crate::Vault::open(&previous, CRASH_TEST_MASTER)
            .unwrap()
            .current_password(),
        "EYRAX-SINTETICA-INICIAL"
    );
    if stage == "before" {
        assert!(!candidate.exists());
        let abandoned = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path != &previous && path.file_name().unwrap() != "prepared.eyrax")
            .collect::<Vec<_>>();
        assert_eq!(abandoned.len(), 1);
        assert_eq!(std::fs::read(&abandoned[0]).unwrap(), bytes);
    } else {
        assert_eq!(std::fs::read(&candidate).unwrap(), bytes);
        let reopened = crate::Vault::open(&candidate, CRASH_TEST_MASTER).unwrap();
        assert_eq!(reopened.revision(), 1);
        assert_eq!(reopened.current_password(), expected_password);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
    }
}

#[test]
fn termination_before_publication_preserves_previous_and_leaves_only_encrypted_temp() {
    terminate_writer_at("before");
}

#[test]
fn termination_after_publication_preserves_complete_reopenable_snapshots() {
    terminate_writer_at("after");
}
