//! One Warren at a time in one home. A second one (a link was pressed, a notification, the icon) says what it was opened with to the
//! first, and leaves.
use std::{fs::{File, TryLockError}, io::{BufRead, BufReader, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, path::Path, time::Duration};

pub struct One { /// held as long as this Warren runs; let go by the system whatever becomes of it
    _lock: Option<File> }
/// `None`: somebody was here first, and has been told.
pub fn first(home: &Path, with: &str, told: impl Fn(String) + Send + 'static) -> Option<One> {
    let (door, note) = (home.join("one.lock"), home.join("one.txt")); let Ok(lock) = File::options().create(true).truncate(false).write(true).open(&door) else { return Some(One { _lock: None }) };
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => { for _ in 0..20 { if tell(&note, with) { return None; } std::thread::sleep(Duration::from_millis(100)); } return None; }
        Err(TryLockError::Error(_)) => return Some(One { _lock: None }), // a disk that cannot: better two than none
    }
    // only whoever can read this home knows the word, and it is heard on this machine only
    let word = crate::random();
    if let Ok(ear) = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)) && let Ok(at) = ear.local_addr() && crate::write(&note, format!("{} {word}\n", at.port()).as_bytes()).is_ok() {
        std::thread::spawn(move || for s in ear.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(2))); let mut line = String::new(); let mut r = BufReader::new(std::io::Read::take(s, 4096));
            if r.read_line(&mut line).is_ok() && let Some(t) = line.trim_end().strip_prefix(&word).and_then(|t| t.strip_prefix(' ')) { told(t.to_string()); let _ = r.into_inner().into_inner().write_all(b"ok\n"); }
        });
    }
    Some(One { _lock: Some(lock) })
}
fn tell(note: &Path, with: &str) -> bool {
    let Ok(t) = std::fs::read_to_string(note) else { return false }; let Some((port, word)) = t.trim().split_once(' ') else { return false }; let Ok(port) = port.parse::<u16>() else { return false };
    crate::sys::let_others_come_forward(); let Ok(mut s) = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), Duration::from_secs(1)) else { return false }; let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let mut said = String::new(); s.write_all(format!("{word} {}\n", with.replace('\n', " ")).as_bytes()).is_ok() && BufReader::new(s).read_line(&mut said).is_ok() && said.starts_with("ok")
}

#[cfg(test)] mod tests {
    use super::*; use std::sync::mpsc;
    #[test] fn the_second_one_tells_the_first_and_leaves() {
        let d = std::env::temp_dir().join(crate::random()); std::fs::create_dir_all(&d).unwrap(); let (to, ear) = mpsc::channel(); let one = first(&d, "", move |t| to.send(t).unwrap()); assert!(one.is_some());
        assert!(first(&d, "warren://chat/12", |_| panic!()).is_none()); assert_eq!(ear.recv_timeout(Duration::from_secs(2)).unwrap(), "warren://chat/12");
        // somebody who does not know the word is not listened to
        let port: u16 = std::fs::read_to_string(d.join("one.txt")).unwrap().split(' ').next().unwrap().parse().unwrap(); let mut s = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap(); s.write_all(b"guess warren://x\n").unwrap(); assert!(ear.recv_timeout(Duration::from_millis(300)).is_err());
        drop(one); assert!(first(&d, "", |_| {}).is_some(), "the door is open again"); std::fs::remove_dir_all(d).unwrap();
    }
}
