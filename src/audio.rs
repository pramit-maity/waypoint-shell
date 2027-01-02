//! A single producer owns the device. The UI publishes a clock, volume and rate.
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Copy)]
struct State {
    at: Instant,
    position: f64,
    speed: f64,
    gain: f64,
    running: bool,
}
pub struct Audio {
    state: Arc<Mutex<State>>,
    stop: Arc<AtomicBool>,
    failed: Arc<AtomicBool>,
}
impl Drop for Audio {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release)
    }
}
impl Audio {
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
    pub fn update(&self, position: f64, running: bool, speed: f64, volume: u8) {
        if let Ok(mut s) = self.state.lock() {
            *s = State {
                position,
                running,
                speed,
                gain: f64::from(volume.min(100)) / 100.,
                at: Instant::now(),
            }
        }
    }
    pub fn start(rate: u32, pcm: Vec<i16>) -> Self {
        let state = Arc::new(Mutex::new(State {
            position: 0.,
            running: false,
            speed: 1.,
            gain: 0.,
            at: Instant::now(),
        }));
        let stop = Arc::new(AtomicBool::new(false));
        let failed = Arc::new(AtomicBool::new(false));
        let a = Self {
            state: state.clone(),
            stop: stop.clone(),
            failed: failed.clone(),
        };
        thread::spawn(move || {
            let mut output = None;
            let mut cursor = -1.;
            let mut buf = vec![0i16; (rate as usize / 50) * 2];
            while !stop.load(Ordering::Acquire) {
                let Ok(s) = state.lock().map(|v| *v) else {
                    break;
                };
                if !s.running {
                    output = None;
                    cursor = -1.;
                    thread::sleep(Duration::from_millis(10));
                    continue;
                }
                if output.is_none() {
                    match device::Output::open(rate) {
                        Ok(o) => output = Some(o),
                        Err(_) => {
                            failed.store(true, Ordering::Release);
                            return;
                        }
                    }
                }
                let now =
                    (s.position / 1000. + s.at.elapsed().as_secs_f64() * s.speed) * rate as f64;
                if cursor < 0. || (cursor - now).abs() > rate as f64 * 0.12 {
                    cursor = now
                }
                if cursor > now + rate as f64 * 0.04 * s.speed || cursor >= (pcm.len() / 2) as f64 {
                    thread::sleep(Duration::from_millis(3));
                    continue;
                }
                for pair in buf.chunks_exact_mut(2) {
                    let p = cursor as usize * 2;
                    for c in 0..2 {
                        pair[c] =
                            (pcm.get(p + c).copied().unwrap_or_default() as f64 * s.gain) as i16;
                    }
                    cursor += s.speed
                }
                if output.as_mut().unwrap().write(&buf).is_err() {
                    failed.store(true, Ordering::Release);
                    break;
                }
            }
        });
        a
    }
}
#[cfg(target_os = "linux")]
mod device {
    use libloading::Library;
    use std::{
        ffi::{c_char, c_void},
        ptr::{null, null_mut},
    };
    #[repr(C)]
    struct Spec {
        format: i32,
        rate: u32,
        channels: u8,
    }
    #[repr(C)]
    struct Attr {
        max: u32,
        target: u32,
        pre: u32,
        min: u32,
        frag: u32,
    }
    type Open = unsafe extern "C" fn(
        *const c_char,
        *const c_char,
        i32,
        *const c_char,
        *const c_char,
        *const Spec,
        *const c_void,
        *const Attr,
        *mut i32,
    ) -> *mut c_void;
    type Write = unsafe extern "C" fn(*mut c_void, *const c_void, usize, *mut i32) -> i32;
    type Close = unsafe extern "C" fn(*mut c_void);
    pub struct Output {
        _lib: Library,
        handle: *mut c_void,
        write: Write,
        close: Close,
    }
    impl Output {
        pub fn open(rate: u32) -> Result<Self, ()> {
            // SAFETY: symbols use the PulseAudio simple ABI. The library lives until after free.
            unsafe {
                let lib = Library::new("libpulse-simple.so.0").map_err(|_| ())?;
                let open = *lib.get::<Open>(b"pa_simple_new\0").map_err(|_| ())?;
                let write = *lib.get::<Write>(b"pa_simple_write\0").map_err(|_| ())?;
                let close = *lib.get::<Close>(b"pa_simple_free\0").map_err(|_| ())?;
                let spec = Spec {
                    format: 3,
                    rate,
                    channels: 2,
                };
                let attr = Attr {
                    max: u32::MAX,
                    target: rate / 10 * 4,
                    pre: 0,
                    min: u32::MAX,
                    frag: u32::MAX,
                };
                let handle = open(
                    null(),
                    c"Waypoint".as_ptr(),
                    1,
                    null(),
                    c"Rustium media".as_ptr(),
                    &spec,
                    null(),
                    &attr,
                    null_mut(),
                );
                if handle.is_null() {
                    return Err(());
                }
                Ok(Self {
                    _lib: lib,
                    handle,
                    write,
                    close,
                })
            }
        }
        pub fn write(&mut self, pcm: &[i16]) -> Result<(), ()> {
            // SAFETY: pa_simple_write copies all bytes before returning.
            if unsafe {
                (self.write)(
                    self.handle,
                    pcm.as_ptr().cast(),
                    size_of_val(pcm),
                    null_mut(),
                )
            } == 0
            {
                Ok(())
            } else {
                Err(())
            }
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            unsafe { (self.close)(self.handle) }
        }
    }
}
#[cfg(windows)]
mod device {
    use std::{collections::VecDeque, ptr::null_mut, thread, time::Duration};
    use windows_sys::Win32::Media::Audio::*;
    const SIZE: u32 = size_of::<WAVEHDR>() as u32;
    struct Block {
        header: Box<WAVEHDR>,
        _samples: Box<[i16]>,
    }
    pub struct Output {
        handle: HWAVEOUT,
        pending: VecDeque<Block>,
    }
    impl Output {
        pub fn open(rate: u32) -> Result<Self, ()> {
            let format = WAVEFORMATEX {
                wFormatTag: WAVE_FORMAT_PCM as u16,
                nChannels: 2,
                nSamplesPerSec: rate,
                nAvgBytesPerSec: 4 * rate,
                nBlockAlign: 4,
                wBitsPerSample: 16,
                cbSize: 0,
            };
            let mut handle = null_mut();
            // SAFETY: no callbacks, valid two-channel PCM format and output handle.
            if unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, &format, 0, 0, 0) } != 0 {
                return Err(());
            }
            Ok(Self {
                handle,
                pending: VecDeque::with_capacity(4),
            })
        }
        fn release(&mut self) -> bool {
            if let Some(front) = self.pending.front_mut() {
                // SAFETY: the two heap allocations stay pinned until unprepare succeeds.
                if unsafe { waveOutUnprepareHeader(self.handle, &raw mut *front.header, SIZE) } != 0
                {
                    return false;
                }
                self.pending.pop_front();
            }
            true
        }
        pub fn write(&mut self, pcm: &[i16]) -> Result<(), ()> {
            let start = std::time::Instant::now();
            while self.pending.len() >= 3 && !self.release() {
                if start.elapsed().as_secs() >= 2 {
                    return Err(());
                }
                thread::sleep(Duration::from_millis(2))
            }
            let mut samples = Box::<[i16]>::from(pcm);
            let mut hdr = Box::new(WAVEHDR {
                lpData: samples.as_mut_ptr().cast(),
                dwBufferLength: size_of_val(pcm) as u32,
                ..Default::default()
            });
            let ptr = &raw mut *hdr;
            // SAFETY: the queue retains header and backing data through reset and unprepare.
            if unsafe { waveOutPrepareHeader(self.handle, ptr, SIZE) } != 0 {
                return Err(());
            }
            self.pending.push_back(Block {
                header: hdr,
                _samples: samples,
            });
            if unsafe { waveOutWrite(self.handle, ptr, SIZE) } == 0 {
                Ok(())
            } else {
                Err(())
            }
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            unsafe {
                waveOutReset(self.handle);
            }
            while !self.pending.is_empty() {
                if !self.release() {
                    std::mem::forget(self.pending.pop_front());
                }
            }
            unsafe {
                waveOutClose(self.handle);
            }
        }
    }
}
#[cfg(not(any(windows, target_os = "linux")))]
mod device {
    pub struct Output;
    impl Output {
        pub fn open(_: u32) -> Result<Self, ()> {
            Err(())
        }
        pub fn write(&mut self, _: &[i16]) -> Result<(), ()> {
            Err(())
        }
    }
}
