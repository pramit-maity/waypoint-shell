//! Host half of the Rustium media worker protocol. Only bounded PCM and BGRA
//! leave the child. A full channel blocks the reader instead of growing memory.
use crate::Result;
use rustium_media::{FINISHED, MAGIC, MAX_AUDIO, MAX_MS, MAX_PIXELS, word};
use std::{
    io::{BufReader, Read, Write},
    process::{Command, Stdio},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::{Duration, Instant},
};
pub enum Packet {
    Ready {
        duration: u32,
        rate: u32,
        pcm: Vec<i16>,
        video: bool,
    },
    Frame {
        ms: u32,
        width: u32,
        height: u32,
        bgra: Vec<u8>,
    },
    End,
    Error(String),
}
pub struct Pipe {
    pub rx: Receiver<Packet>,
    stop: Arc<AtomicBool>,
}
impl Drop for Pipe {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release)
    }
}
impl Pipe {
    pub fn open(data: Arc<Vec<u8>>, start: u32) -> Self {
        let (tx, rx) = mpsc::sync_channel(3);
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        thread::spawn(move || {
            if let Err(e) = run(data, start, &tx, flag) {
                let _ = tx.send(Packet::Error(e));
            }
        });
        Self { rx, stop }
    }
}
fn run(
    data: Arc<Vec<u8>>,
    start: u32,
    tx: &SyncSender<Packet>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    if data.len() > rustium_media::BYTES || start > MAX_MS {
        return Err("Media limit".into());
    }
    let mut path = std::env::current_exe().map_err(|e| e.to_string())?;
    path.set_file_name(if cfg!(windows) {
        "waypoint-media.exe"
    } else {
        "waypoint-media"
    });
    let mut cmd = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .arg("--decode-v1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Media worker is missing")?;
    let _guard = match browser_image::worker::attach_media(&child) {
        Ok(g) => g,
        Err(_) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Could not start isolated worker".into());
        }
    };
    let mut input = child.stdin.take().ok_or("Worker input")?;
    let mut output = BufReader::new(child.stdout.take().ok_or("Worker output")?);
    let (finished, done) = mpsc::channel();
    let send = tx.clone();
    let reader = thread::spawn(move || {
        let result = input
            .write_all(&start.to_le_bytes())
            .and_then(|_| input.write_all(&data));
        drop(input);
        drop(data);
        let result = result
            .map_err(|_| "Media transfer stopped".to_string())
            .and_then(|_| receive(&mut output, &send, start, &finished));
        let _ = finished.send(true);
        result
    });
    let mut ready = false;
    let began = Instant::now();
    loop {
        match done.recv_timeout(Duration::from_millis(75)) {
            Ok(false) => ready = true,
            Ok(true) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            _ => {}
        }
        if stop.load(Ordering::Acquire) || began.elapsed().as_secs() > if ready { 3600 } else { 35 }
        {
            let _ = child.kill();
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    reader.join().map_err(|_| "Media worker interrupted")?
}
fn receive(
    r: &mut impl Read,
    tx: &SyncSender<Packet>,
    start: u32,
    ready: &mpsc::Sender<bool>,
) -> Result<()> {
    if word(r)? != MAGIC {
        return Err("Unexpected media response".into());
    }
    let (duration, rate, n, mode) = (word(r)?, word(r)?, word(r)? as usize, word(r)?);
    if duration == 0
        || duration > MAX_MS
        || start >= duration
        || n > MAX_AUDIO
        || n % 2 != 0
        || mode > 1
        || (n > 0 && !(8000..=48000).contains(&rate))
        || (n == 0 && (rate != 0 || mode == 0))
    {
        return Err("Invalid media dimensions".into());
    }
    let mut pcm = Vec::with_capacity(n);
    let mut chunk = [0; 16384];
    while pcm.len() < n {
        let len = ((n - pcm.len()) * 2).min(chunk.len());
        r.read_exact(&mut chunk[..len])
            .map_err(|_| "Truncated audio")?;
        pcm.extend(
            chunk[..len]
                .chunks_exact(2)
                .map(|p| i16::from_le_bytes([p[0], p[1]])),
        );
    }
    let _ = ready.send(false);
    tx.send(Packet::Ready {
        duration,
        rate,
        pcm,
        video: mode == 1,
    })
    .map_err(|_| "Closed")?;
    let mut last = start;
    for _ in 0..=72_000 {
        let ms = word(r)?;
        if ms == FINISHED {
            return tx.send(Packet::End).map_err(|_| "Closed".into());
        }
        let (width, height) = (word(r)?, word(r)?);
        if mode == 0
            || ms < last
            || ms > MAX_MS
            || width == 0
            || height == 0
            || width > 1280
            || height > 720
            || u64::from(width) * u64::from(height) > MAX_PIXELS as u64
        {
            return Err("Invalid frame".into());
        }
        last = ms;
        let mut bgra = vec![0; width as usize * height as usize * 4];
        r.read_exact(&mut bgra).map_err(|_| "Truncated video")?;
        tx.send(Packet::Frame {
            ms,
            width,
            height,
            bgra,
        })
        .map_err(|_| "Closed")?;
    }
    Err("Frame limit".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn packets(values: &[u32]) -> Result<Receiver<Packet>> {
        let (tx, rx) = mpsc::sync_channel(4);
        let (flag, _) = mpsc::channel();
        let bytes = values
            .iter()
            .flat_map(|n| n.to_le_bytes())
            .collect::<Vec<_>>();
        receive(&mut &bytes[..], &tx, 0, &flag)?;
        Ok(rx)
    }
    #[test]
    fn reject_bad_data() {
        for bad in [
            vec![MAGIC, 501, 0, 0, 1, 50, u32::MAX, 1],
            vec![MAGIC, 4, 8000, u32::MAX, 0],
            vec![MAGIC, 999999, 0, 0, 1],
            vec![MAGIC, 1, 0, 0, 1, 0, 100, 100],
        ] {
            assert!(packets(&bad).is_err())
        }
    }
    #[test]
    fn one_frame() {
        let rx = packets(&[MAGIC, 1000, 0, 0, 1, 0, 1, 1, 0xff552200, FINISHED]).unwrap();
        assert!(matches!(rx.recv(), Ok(Packet::Ready { video: true, .. })));
        assert!(matches!(rx.recv(),Ok(Packet::Frame{bgra,..}) if bgra==[0,34,85,255]));
        assert!(matches!(rx.recv(), Ok(Packet::End)));
    }
}
