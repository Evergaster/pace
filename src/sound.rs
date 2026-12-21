use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};

const MAX_VOICES: usize = 16;
const REOPEN_COOLDOWN: Duration = Duration::from_secs(2);

const NK_CREAMS: [&[u8]; 6] = [
    include_bytes!("../assets/sounds/nk_creams/1.wav"),
    include_bytes!("../assets/sounds/nk_creams/2.wav"),
    include_bytes!("../assets/sounds/nk_creams/3.wav"),
    include_bytes!("../assets/sounds/nk_creams/4.wav"),
    include_bytes!("../assets/sounds/nk_creams/5.wav"),
    include_bytes!("../assets/sounds/nk_creams/6.wav"),
];

const AKKO_LAVENDERS: [&[u8]; 10] = [
    include_bytes!("../assets/sounds/akko_lavenders/1.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/2.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/3.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/4.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/5.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/6.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/7.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/8.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/9.wav"),
    include_bytes!("../assets/sounds/akko_lavenders/10.wav"),
];

/// Decoded interleaved stereo PCM normalized to `-1.0..=1.0`.
#[derive(Clone, Debug)]
struct Sample {
    pcm: Vec<f32>,
    frames: usize,
    rate: f32,
}

struct LazyPackCache {
    nk_creams: OnceLock<Vec<Arc<Sample>>>,
    akko_lavenders: OnceLock<Vec<Arc<Sample>>>,
}

fn decode_pack(raw: &[&[u8]]) -> Vec<Arc<Sample>> {
    raw.iter()
        .filter_map(|b| parse_wav(b).map(Arc::new))
        .collect()
}

impl LazyPackCache {
    const fn new() -> Self {
        Self {
            nk_creams: OnceLock::new(),
            akko_lavenders: OnceLock::new(),
        }
    }

    fn get(&self, name: &str) -> &[Arc<Sample>] {
        match name {
            "akko_lavenders" => self
                .akko_lavenders
                .get_or_init(|| decode_pack(&AKKO_LAVENDERS)),
            _ => self.nk_creams.get_or_init(|| decode_pack(&NK_CREAMS)),
        }
    }
}

fn packs() -> &'static LazyPackCache {
    static PACKS: LazyPackCache = LazyPackCache::new();
    &PACKS
}

fn read_u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    let slice = bytes.get(off..off + 2)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    let slice = bytes.get(off..off + 4)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn parse_wav(data: &[u8]) -> Option<Sample> {
    if data.len() < 44 || data.get(0..4)? != b"RIFF" || data.get(8..12)? != b"WAVE" {
        return None;
    }

    let mut offset = 12usize;
    let mut fmt: Option<(u16, u16, u32, u16)> = None;
    let mut pcm_bytes: Option<&[u8]> = None;

    while offset + 8 <= data.len() {
        let chunk_id = data.get(offset..offset + 4)?;
        let chunk_size = read_u32_le(data, offset + 4)? as usize;
        offset += 8;

        if chunk_id == b"fmt " && chunk_size >= 16 && offset + chunk_size <= data.len() {
            let audio_format = read_u16_le(data, offset)?;
            let channels = read_u16_le(data, offset + 2)?;
            let rate = read_u32_le(data, offset + 4)?;
            let bits = read_u16_le(data, offset + 14)?;
            fmt = Some((audio_format, channels, rate, bits));
        } else if chunk_id == b"data" {
            let end = offset.saturating_add(chunk_size).min(data.len());
            pcm_bytes = data.get(offset..end);
            break;
        }

        offset = offset.saturating_add(chunk_size);
        if !chunk_size.is_multiple_of(2) {
            offset = offset.saturating_add(1);
        }
    }

    let (audio_format, channels, rate, bits) = fmt?;
    let raw = pcm_bytes?;
    if audio_format != 1 || bits != 16 || rate == 0 || (channels != 1 && channels != 2) {
        return None;
    }

    const INV_I16: f32 = 1.0 / 32768.0;
    let total_i16 = raw.len() / 2;
    if total_i16 == 0 {
        return None;
    }

    let pcm = if channels == 1 {
        let mut out = Vec::with_capacity(total_i16 * 2);
        for &chunk in raw.as_chunks::<2>().0 {
            let s = i16::from_le_bytes(chunk) as f32 * INV_I16;
            out.push(s);
            out.push(s);
        }
        out
    } else {
        let frames = total_i16 / 2;
        let mut out = Vec::with_capacity(frames * 2);
        for &chunk in raw[..frames * 4].as_chunks::<2>().0 {
            let s = i16::from_le_bytes(chunk) as f32 * INV_I16;
            out.push(s);
        }
        out
    };

    let frames = pcm.len() / 2;
    if frames == 0 {
        return None;
    }

    Some(Sample {
        pcm,
        frames,
        rate: rate as f32,
    })
}

#[derive(Default)]
struct Voice {
    sample: Option<Arc<Sample>>,
    pos: f32,
    step: f32,
    volume: f32,
}

struct Mixer {
    voices: [Voice; MAX_VOICES],
    out_rate: f32,
    rng_state: u64,
}

impl Mixer {
    fn new(out_rate: f32) -> Self {
        Self {
            voices: std::array::from_fn(|_| Voice::default()),
            out_rate: out_rate.max(8_000.0),
            rng_state: 0x9E37_79B9_7F4A_7C15,
        }
    }

    fn next_rand(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        self.rng_state = self.rng_state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng_state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z as usize) % bound
    }

    fn trigger(&mut self, pack_name: &str, volume: f32) {
        let list = packs().get(pack_name);
        if list.is_empty() {
            return;
        }
        let idx = self.next_rand(list.len());
        let sample = Arc::clone(&list[idx]);
        self.trigger_sample(sample, volume);
    }

    fn trigger_sample(&mut self, sample: Arc<Sample>, volume: f32) {
        let mut chosen = 0usize;
        let mut max_pos = -1.0f32;
        for (i, v) in self.voices.iter().enumerate() {
            if v.sample.is_none() {
                chosen = i;
                break;
            }
            if v.pos > max_pos {
                max_pos = v.pos;
                chosen = i;
            }
        }
        let step = sample.rate / self.out_rate;
        self.voices[chosen] = Voice {
            sample: Some(sample),
            pos: 0.0,
            step,
            volume: volume.clamp(0.0, 1.0),
        };
    }

    fn next_frame(&mut self) -> (f32, f32) {
        let mut mix_l = 0.0f32;
        let mut mix_r = 0.0f32;

        for voice in &mut self.voices {
            let Some(sample) = voice.sample.as_ref() else {
                continue;
            };
            let idx = voice.pos as usize;
            if idx >= sample.frames {
                voice.sample = None;
                continue;
            }
            let frac = voice.pos - idx as f32;
            let base = idx * 2;
            let l0 = sample.pcm[base];
            let r0 = sample.pcm[base + 1];
            let (l, r) = if idx + 1 < sample.frames {
                let l1 = sample.pcm[base + 2];
                let r1 = sample.pcm[base + 3];
                (l0 + (l1 - l0) * frac, r0 + (r1 - r0) * frac)
            } else {
                (l0, r0)
            };
            mix_l += l * voice.volume;
            mix_r += r * voice.volume;
            voice.pos += voice.step;
            if voice.pos >= sample.frames as f32 {
                voice.sample = None;
            }
        }

        (mix_l.clamp(-1.0, 1.0), mix_r.clamp(-1.0, 1.0))
    }

    fn has_active(&self) -> bool {
        self.voices.iter().any(|v| v.sample.is_some())
    }
}

fn render_buffer<T>(data: &mut [T], channels: usize, mixer_lock: &Arc<Mutex<Mixer>>)
where
    T: SizedSample + FromSample<f32>,
{
    let ch = channels.max(1);
    let Ok(mut mixer) = mixer_lock.try_lock() else {
        data.fill(T::EQUILIBRIUM);
        return;
    };
    if !mixer.has_active() {
        data.fill(T::EQUILIBRIUM);
        return;
    }

    for frame in data.chunks_mut(ch) {
        let (l, r) = mixer.next_frame();
        if ch == 1 {
            frame[0] = T::from_sample((l + r) * 0.5);
        } else {
            frame[0] = T::from_sample(l);
            frame[1] = T::from_sample(r);
            for extra in &mut frame[2..] {
                *extra = T::EQUILIBRIUM;
            }
        }
    }
}

fn should_reopen_stream(
    want_active: bool,
    has_stream: bool,
    stream_failed: bool,
    last_attempt: Option<Instant>,
    now: Instant,
) -> bool {
    if !want_active {
        return false;
    }
    if has_stream && !stream_failed {
        return false;
    }
    match last_attempt {
        Some(prev) => now.saturating_duration_since(prev) >= REOPEN_COOLDOWN,
        None => true,
    }
}

fn open_output_stream(
    stream_failed: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
) -> Result<(Stream, Arc<Mutex<Mixer>>), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "No audio output device available".to_owned())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("Audio output config unavailable: {e}"))?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels as usize;
    let out_rate = config.sample_rate as f32;

    let mixer = Arc::new(Mutex::new(Mixer::new(out_rate)));
    let cb_mixer = Arc::clone(&mixer);
    let err_flag = Arc::clone(&stream_failed);
    let err_msg = Arc::clone(&last_error);
    let err_fn = move |err| {
        err_flag.store(true, Ordering::Release);
        if let Ok(mut guard) = err_msg.lock() {
            *guard = Some(format!("Audio stream error: {err}"));
        }
    };

    let stream = match sample_format {
        SampleFormat::F32 => device.build_output_stream(
            config,
            move |data: &mut [f32], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        SampleFormat::F64 => device.build_output_stream(
            config,
            move |data: &mut [f64], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        SampleFormat::I16 => device.build_output_stream(
            config,
            move |data: &mut [i16], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_output_stream(
            config,
            move |data: &mut [u16], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        SampleFormat::I32 => device.build_output_stream(
            config,
            move |data: &mut [i32], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        SampleFormat::U32 => device.build_output_stream(
            config,
            move |data: &mut [u32], _| render_buffer(data, channels, &cb_mixer),
            err_fn,
            None,
        ),
        other => return Err(format!("Unsupported audio sample format: {other:?}")),
    }
    .map_err(|e| format!("Failed to open audio stream: {e}"))?;

    stream
        .play()
        .map_err(|e| format!("Failed to start audio stream: {e}"))?;
    stream_failed.store(false, Ordering::Release);
    if let Ok(mut guard) = last_error.lock() {
        *guard = None;
    }
    Ok((stream, mixer))
}

pub struct SoundManager {
    pub pack: String,
    pub volume: f64,
    stream: Option<Stream>,
    mixer: Option<Arc<Mutex<Mixer>>>,
    stream_failed: Arc<AtomicBool>,
    last_error: Arc<Mutex<Option<String>>>,
    last_reopen_at: Option<Instant>,
}

impl SoundManager {
    pub fn new(pack: String, volume: f64) -> Self {
        let mut mgr = Self {
            pack,
            volume: volume.clamp(0.0, 1.0),
            stream: None,
            mixer: None,
            stream_failed: Arc::new(AtomicBool::new(false)),
            last_error: Arc::new(Mutex::new(None)),
            last_reopen_at: None,
        };
        mgr.sync_backend(true);
        mgr
    }

    pub fn set_pack(&mut self, pack: &str) {
        self.pack = pack.to_owned();
        self.sync_backend(true);
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn status_message(&self) -> Option<String> {
        if self.pack == "off" {
            return None;
        }
        if let Ok(guard) = self.last_error.lock()
            && let Some(msg) = guard.as_ref()
        {
            return Some(msg.clone());
        }
        if self.stream.is_none() || self.stream_failed.load(Ordering::Acquire) {
            return Some("Audio output unavailable".to_owned());
        }
        None
    }

    fn sync_backend(&mut self, force: bool) {
        let want_active = self.pack != "off";
        if !want_active {
            self.stream = None;
            self.mixer = None;
            self.stream_failed.store(false, Ordering::Release);
            self.last_reopen_at = None;
            if let Ok(mut guard) = self.last_error.lock() {
                *guard = None;
            }
            return;
        }

        let now = Instant::now();
        let failed = self.stream_failed.load(Ordering::Acquire);
        let should_try = if force {
            self.stream.is_none() || failed
        } else {
            should_reopen_stream(
                want_active,
                self.stream.is_some(),
                failed,
                self.last_reopen_at,
                now,
            )
        };
        if !should_try {
            return;
        }

        // Drop the broken stream before reopening so the audio backend releases it cleanly.
        self.stream = None;
        self.mixer = None;
        self.last_reopen_at = Some(now);
        match open_output_stream(
            Arc::clone(&self.stream_failed),
            Arc::clone(&self.last_error),
        ) {
            Ok((stream, mixer)) => {
                self.stream = Some(stream);
                self.mixer = Some(mixer);
            }
            Err(err) => {
                if let Ok(mut guard) = self.last_error.lock() {
                    *guard = Some(err);
                }
            }
        }
    }

    pub fn play_click(&mut self) {
        if self.pack == "off" || self.volume <= 0.001 {
            return;
        }
        self.sync_backend(false);
        let Some(mixer) = self.mixer.as_ref() else {
            return;
        };
        if let Ok(mut guard) = mixer.lock() {
            guard.trigger(&self.pack, self.volume as f32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lazy_pack_cache_should_decode_only_requested_pack() {
        let cache = LazyPackCache::new();
        assert!(cache.nk_creams.get().is_none());
        assert!(cache.akko_lavenders.get().is_none());

        let nk = cache.get("nk_creams");
        assert_eq!(nk.len(), NK_CREAMS.len());
        assert!(cache.nk_creams.get().is_some());
        assert!(cache.akko_lavenders.get().is_none());

        let akko = cache.get("akko_lavenders");
        assert_eq!(akko.len(), AKKO_LAVENDERS.len());
        assert!(cache.akko_lavenders.get().is_some());
    }

    #[test]
    fn embedded_wavs_should_parse_cleanly() {
        let p = packs();
        let nk = p.get("nk_creams");
        let akko = p.get("akko_lavenders");
        assert_eq!(nk.len(), NK_CREAMS.len());
        assert_eq!(akko.len(), AKKO_LAVENDERS.len());
        for s in nk.iter().chain(akko.iter()) {
            assert!(s.frames > 0);
            assert_eq!(s.pcm.len(), s.frames * 2);
            assert!(s.rate >= 8_000.0);
        }
    }

    #[test]
    fn mixer_should_play_resample_and_deactivate_voice() {
        let sample = Arc::new(Sample {
            pcm: vec![0.5, -0.5, 1.0, -1.0],
            frames: 2,
            rate: 44_100.0,
        });
        let mut mixer = Mixer::new(88_200.0);
        mixer.trigger_sample(sample, 0.5);
        assert!(mixer.has_active());

        let (l0, r0) = mixer.next_frame();
        assert!((l0 - 0.25).abs() < 1e-5);
        assert!((r0 + 0.25).abs() < 1e-5);

        let (l1, r1) = mixer.next_frame();
        assert!((l1 - 0.375).abs() < 1e-5);
        assert!((r1 + 0.375).abs() < 1e-5);

        // At 2x output rate, 2 source frames finish in 4 output frames.
        let _ = mixer.next_frame();
        let _ = mixer.next_frame();
        assert!(!mixer.has_active());
    }

    #[test]
    fn should_reopen_stream_should_rate_limit_recovery_attempts() {
        let t0 = Instant::now();
        // Disabled sound never reopens.
        assert!(!should_reopen_stream(false, false, true, None, t0));
        // Healthy active stream does not reopen.
        assert!(!should_reopen_stream(true, true, false, None, t0));
        // Missing or failed stream reopens on first attempt.
        assert!(should_reopen_stream(true, false, false, None, t0));
        assert!(should_reopen_stream(true, true, true, None, t0));
        // Respects cooldown window after a recent attempt.
        assert!(!should_reopen_stream(
            true,
            true,
            true,
            Some(t0),
            t0 + Duration::from_millis(500)
        ));
        assert!(should_reopen_stream(
            true,
            true,
            true,
            Some(t0),
            t0 + REOPEN_COOLDOWN
        ));
        assert!(should_reopen_stream(
            true,
            false,
            false,
            Some(t0),
            t0 + REOPEN_COOLDOWN
        ));
    }
}
