//! Bounded Rustium media decoding. Only the worker parses untrusted media.
//! Wire values are little-endian. Video is BGRA8 in presentation order.
#![forbid(unsafe_code)]
use rust_h264::{
    decoder::{Frame, OrderedDecoder},
    nal::{NalUnit, NalUnitType, parse_avcc, parse_sps_info},
};
use std::{
    io::{self, Cursor, Read, Write},
    sync::Arc,
};
use symphonia::core::{
    audio::SampleBuffer, formats::FormatOptions, io::MediaSourceStream, probe::Hint,
};
type Result<T> = std::result::Result<T, String>;
pub const BYTES: usize = 48 << 20;
pub const MAX_MS: u32 = 600_000;
pub const MAX_PIXELS: usize = 1280 * 720;
pub const MAX_AUDIO: usize = 48_000 * 600 * 2;
pub const MAGIC: u32 = u32::from_le_bytes(*b"RSM1");
pub const FINISHED: u32 = u32::MAX;
pub const AUDIO_ONLY: u32 = 0;
pub const VIDEO: u32 = 1;

fn audio(data: Arc<[u8]>) -> Result<(u32, Vec<i16>)> {
    let input = MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default());
    let mut format = symphonia::default::get_probe()
        .format(
            &Hint::new(),
            input,
            &FormatOptions {
                enable_gapless: true,
                ..Default::default()
            },
            &Default::default(),
        )
        .map_err(|_| "Unknown media")?
        .format;
    let (id, mut decoder) = format
        .tracks()
        .iter()
        .find_map(|t| {
            symphonia::default::get_codecs()
                .make(&t.codec_params, &Default::default())
                .ok()
                .map(|d| (t.id, d))
        })
        .ok_or("No supported audio")?;
    let mut rate = 0;
    let mut pcm = Vec::new();
    for _ in 0..200_000 {
        let p = match format.next_packet() {
            Ok(x) => x,
            Err(symphonia::core::errors::Error::IoError(e))
                if e.kind() == io::ErrorKind::UnexpectedEof =>
            {
                break;
            }
            _ => return Err("Invalid audio stream".into()),
        };
        if p.track_id() != id {
            continue;
        }
        let block = decoder.decode(&p).map_err(|_| "Audio decode error")?;
        let spec = *block.spec();
        let channels = spec.channels.count();
        if !(1..=2).contains(&channels)
            || !(8000..=48000).contains(&spec.rate)
            || (rate != 0 && rate != spec.rate)
            || block.capacity() > 1_048_576
        {
            return Err("Unsupported audio layout".into());
        }
        rate = spec.rate;
        let mut buf = SampleBuffer::<i16>::new(block.capacity() as u64, spec);
        buf.copy_interleaved_ref(block);
        if pcm.len() + buf.samples().len() * 2 / channels > rate as usize * 1200 {
            return Err("Audio exceeds ten minutes".into());
        }
        if channels == 2 {
            pcm.extend_from_slice(buf.samples())
        } else {
            for &v in buf.samples() {
                pcm.extend([v, v]);
            }
        }
    }
    if pcm.is_empty() {
        return Err("No audio samples".into());
    }
    Ok((rate, pcm))
}
struct Stream {
    decoder: OrderedDecoder<i64>,
    id: u32,
    count: u32,
    scale: i64,
    length: usize,
    ms: u32,
    full: bool,
    hd: bool,
    first: Option<i64>,
}
impl Stream {
    fn config(t: &mp4::Mp4Track) -> Result<Self> {
        let cfg = &t
            .trak
            .mdia
            .minf
            .stbl
            .stsd
            .avc1
            .as_ref()
            .ok_or("Video must be H.264")?
            .avcc;
        let scale = t.timescale() as i64;
        let count = t.sample_count();
        if scale == 0 || !(1..=72_000).contains(&count) {
            return Err("Unsupported sample table".into());
        }
        let dur = t.duration().as_millis();
        if !(1..=MAX_MS as u128).contains(&dur) {
            return Err("Video duration unsupported".into());
        }
        let mut s = Self {
            decoder: OrderedDecoder::with_max_depth(16),
            id: t.track_id(),
            count,
            scale,
            length: usize::from(cfg.length_size_minus_one) + 1,
            ms: dur as u32,
            full: false,
            hd: false,
            first: None,
        };
        if cfg.sequence_parameter_sets.is_empty() || cfg.picture_parameter_sets.is_empty() {
            return Err("Missing video parameters".into());
        }
        for bytes in cfg
            .sequence_parameter_sets
            .iter()
            .chain(cfg.picture_parameter_sets.iter())
            .map(|p| &p.bytes)
        {
            let n = [&(bytes.len() as u32).to_be_bytes()[..], bytes].concat();
            let units = parse_avcc(&n, 4);
            let unit = units.first().ok_or("Bad AVC parameters")?;
            s.check(unit)?;
            s.decoder
                .decode_nal_with_meta(unit, 0)
                .map_err(|_| "Invalid H.264 header")?;
        }
        Ok(s)
    }
    fn check(&mut self, n: &NalUnit) -> Result<()> {
        if n.nal_unit_type == NalUnitType::Sps {
            let info = parse_sps_info(n).map_err(|_| "Invalid H.264 parameters")?;
            if info.coded_width > 2048
                || info.coded_height > 2048
                || u64::from(info.coded_width) * u64::from(info.coded_height) > 1920 * 1088
                || info.reference_frames > 16
                || info.bit_depth_luma != 8
                || info.chroma_format != 1
                || !info.progressive
            {
                return Err("Requires progressive 8-bit 4:2:0 up to 1080p".into());
            }
            self.full = info.full_range;
            self.hd = info.matrix == 1 || (info.matrix == 2 && info.height >= 720);
        }
        Ok(())
    }
    fn frame(&mut self, (f, ts): (Frame, i64), out: &mut impl Write, from: u32) -> Result<()> {
        let zero = *self.first.get_or_insert(ts);
        let time = (ts - zero).max(0) * 1000 / self.scale;
        if time > MAX_MS as i64 {
            return Err("Timestamp out of range".into());
        }
        if time < i64::from(from) {
            return Ok(());
        }
        let (w, h) = (f.width as usize, f.height as usize);
        if w < 2
            || h < 2
            || w % 2 != 0
            || h % 2 != 0
            || w * h > 1920 * 1088
            || f.bit_depth != 8
            || f.chroma_height() != f.height / 2
        {
            return Err("Unsupported frame size".into());
        }
        let scale = (w as f64 / 1280.).max(h as f64 / 720.).max(1.);
        let (ow, oh) = (
            ((w as f64 / scale) as usize).max(1),
            ((h as f64 / scale) as usize).max(1),
        );
        let mut bgra = Vec::with_capacity(ow * oh * 4);
        let (rv, gu, gv, bu) = match (self.hd, self.full) {
            (false, false) => (409, 100, 208, 516),
            (false, true) => (359, 88, 183, 454),
            (true, false) => (459, 55, 136, 541),
            (true, true) => (403, 48, 120, 475),
        };
        let c = |v: i32| ((v + 128) >> 8).clamp(0, 255) as u8;
        for y in 0..oh {
            let iy = y * h / oh;
            for x in 0..ow {
                let ix = x * w / ow;
                let uv = (iy / 2) * (w / 2) + ix / 2;
                let (l, u, v) = (
                    f.y[iy * w + ix] as i32,
                    f.u[uv] as i32 - 128,
                    f.v[uv] as i32 - 128,
                );
                let l = if self.full { 256 * l } else { 298 * (l - 16) };
                bgra.extend([c(l + bu * u), c(l - gu * u - gv * v), c(l + rv * v), 255]);
            }
        }
        words(out, &[time as u32, ow as u32, oh as u32])?;
        out.write_all(&bgra).map_err(|e| e.to_string())
    }
    fn run(
        &mut self,
        file: &mut mp4::Mp4Reader<Cursor<Arc<[u8]>>>,
        out: &mut impl Write,
        from: u32,
    ) -> Result<()> {
        // Seek from a sync sample and preserve the track's original timeline.
        // Decode from the beginning when the container has no sync index.
        let mut first_sample = 1;
        if from > 0 && !file.is_fragmented() {
            let sync = file.tracks()[&self.id]
                .trak
                .mdia
                .minf
                .stbl
                .stss
                .as_ref()
                .map(|v| v.entries.clone())
                .unwrap_or_default();
            if sync.len() > self.count as usize {
                return Err("Bad sync sample index".into());
            }
            if !sync.is_empty() {
                let first = file
                    .read_sample(self.id, 1)
                    .map_err(|_| "Initial sample")?
                    .ok_or("Initial sample")?;
                if first.start_time > self.scale as u64 * 620 {
                    return Err("Invalid initial time".into());
                }
                let zero = first.start_time as i64 + i64::from(first.rendering_offset);
                let target = zero + i64::from(from) * self.scale / 1000;
                let (mut low, mut high) = (0, sync.len());
                while low < high {
                    let mid = low + (high - low) / 2;
                    let key = sync[mid];
                    if key == 0 || key > self.count {
                        return Err("Bad sync sample".into());
                    }
                    let pkt = file
                        .read_sample(self.id, key)
                        .map_err(|_| "Seek error")?
                        .ok_or("Missing sync frame")?;
                    if pkt.start_time > self.scale as u64 * 620 {
                        return Err("Bad sync timestamp".into());
                    }
                    if pkt.start_time as i64 + i64::from(pkt.rendering_offset) <= target {
                        first_sample = key;
                        low = mid + 1;
                    } else {
                        high = mid
                    }
                }
                if first_sample > 1 {
                    self.first = Some(zero)
                }
            }
        }
        for i in first_sample..=self.count {
            let s = file
                .read_sample(self.id, i)
                .map_err(|_| "Bad video packet")?
                .ok_or("Missing packet")?;
            if s.bytes.len() > 8 << 20 || s.start_time > self.scale as u64 * 620 {
                return Err("Oversized packet".into());
            }
            let ts = s.start_time as i64 + i64::from(s.rendering_offset);
            for n in parse_avcc(&s.bytes, self.length) {
                self.check(&n)?;
                for f in self
                    .decoder
                    .decode_nal_with_meta(&n, ts)
                    .map_err(|_| "Video decoding failed")?
                {
                    self.frame(f, out, from)?;
                }
            }
        }
        for f in self.decoder.flush_with_meta() {
            self.frame(f, out, from)?
        }
        if self.first.is_none() {
            return Err("Empty video".into());
        }
        Ok(())
    }
}
fn words(out: &mut impl Write, v: &[u32]) -> Result<()> {
    for n in v {
        out.write_all(&n.to_le_bytes()).map_err(|e| e.to_string())?
    }
    Ok(())
}
pub fn word(r: &mut impl Read) -> Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)
        .map_err(|_| "Media worker stopped or unsupported media")?;
    Ok(u32::from_le_bytes(b))
}
pub fn decode(data: Arc<[u8]>, out: &mut impl Write, from: u32) -> Result<()> {
    if !(12..=BYTES).contains(&data.len()) || from > MAX_MS {
        return Err("Invalid media or seek".into());
    }
    let mut input = None;
    if data.get(4..8) == Some(b"ftyp") {
        let file = mp4::Mp4Reader::read_header(Cursor::new(data.clone()), data.len() as u64)
            .map_err(|_| "Invalid MP4")?;
        if let Some(t) = file
            .tracks()
            .values()
            .filter(|t| matches!(t.track_type(), Ok(mp4::TrackType::Video)))
            .min_by_key(|t| t.track_id())
        {
            let stream = Stream::config(t)?;
            input = Some((stream, file));
        }
    }
    let (rate, samples) = match audio(data) {
        Ok(a) => a,
        Err(_) if input.is_some() => (0, vec![]),
        Err(e) => return Err(e),
    };
    let ms = if rate > 0 {
        (samples.len() as u64 * 500 / u64::from(rate)) as u32
    } else {
        0
    }
    .max(input.as_ref().map_or(0, |i| i.0.ms));
    words(
        out,
        &[
            MAGIC,
            ms,
            rate,
            samples.len() as u32,
            if input.is_some() { VIDEO } else { AUDIO_ONLY },
        ],
    )?;
    for chunk in samples.chunks(8192) {
        let b: Vec<_> = chunk.iter().flat_map(|x| x.to_le_bytes()).collect();
        out.write_all(&b).map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    if let Some((mut s, mut file)) = input {
        s.run(&mut file, out, from)?;
    }
    words(out, &[FINISHED])?;
    out.flush().map_err(|e| e.to_string())
}
