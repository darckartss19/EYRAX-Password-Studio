use eyrax_desktop_session::native_messaging::{read_frame, write_frame, MAX_MESSAGE};
use std::io::{self, Cursor, Read};

#[test]
fn frames_round_trip_utf8_and_multiple_messages() {
    let mut bytes = Vec::new();
    write_frame(&mut bytes, br#"{"action":"status"}"#).unwrap();
    write_frame(&mut bytes, "{\"value\":\"á\\n\"}".as_bytes()).unwrap();
    let mut input = Cursor::new(bytes);
    assert_eq!(
        read_frame(&mut input).unwrap().unwrap().as_slice(),
        br#"{"action":"status"}"#
    );
    assert_eq!(
        read_frame(&mut input).unwrap().unwrap().as_slice(),
        "{\"value\":\"á\\n\"}".as_bytes()
    );
    assert!(read_frame(&mut input).unwrap().is_none());
}

#[test]
fn partial_header_payload_and_invalid_lengths_are_errors() {
    for bytes in [
        vec![1],
        vec![1, 0, 0],
        vec![2, 0, 0, 0, b'{'],
        vec![0; 4],
        ((MAX_MESSAGE + 1) as u32).to_ne_bytes().to_vec(),
        u32::MAX.to_ne_bytes().to_vec(),
    ] {
        assert!(read_frame(&mut Cursor::new(bytes)).is_err());
    }
    assert!(write_frame(&mut Vec::new(), &[]).is_err());
    assert!(write_frame(&mut Vec::new(), &vec![0; MAX_MESSAGE + 1]).is_err());
}

struct Fragmented {
    bytes: Cursor<Vec<u8>>,
    interrupted: bool,
}
impl Read for Fragmented {
    fn read(&mut self, output: &mut [u8]) -> io::Result<usize> {
        self.interrupted = !self.interrupted;
        if self.interrupted {
            return Err(io::ErrorKind::Interrupted.into());
        }
        self.bytes.read(&mut output[..1])
    }
}

#[test]
fn fragmented_interrupted_reads_and_boundary_size_work() {
    let payload = vec![b'x'; MAX_MESSAGE];
    let mut bytes = Vec::new();
    write_frame(&mut bytes, &payload).unwrap();
    let mut source = Fragmented {
        bytes: Cursor::new(bytes),
        interrupted: false,
    };
    assert_eq!(
        read_frame(&mut source).unwrap().unwrap().as_slice(),
        payload
    );
    assert!(read_frame(&mut source).unwrap().is_none());
}
