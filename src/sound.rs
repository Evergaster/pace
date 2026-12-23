use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
use rune::Waker;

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

const RUBBER_KEYS: [&[u8]; 5] = [
    include_bytes!("../assets/sounds/rubber_keys/1.wav"),
    include_bytes!("../assets/sounds/rubber_keys/2.wav"),
    include_bytes!("../assets/sounds/rubber_keys/3.wav"),
    include_bytes!("../assets/sounds/rubber_keys/4.wav"),
    include_bytes!("../assets/sounds/rubber_keys/5.wav"),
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
    rubber_keys: OnceLock<Vec<Arc<Sample>>>,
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
            rubber_keys: OnceLock::new(),
        }
    }

    fn get(&self, name: &str) -> &[Arc<Sample>] {
        match name {
            "akko_lavenders" => self
                .akko_lavenders
                .get_or_init(|| decode_pack(&AKKO_LAVENDERS)),
            "rubber_keys" => self.rubber_keys.get_or_init(|| decode_pack(&RUBBER_KEYS)),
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

enum AudioCmd {
    Reopen,
    Close,
}

struct AudioShared {
    want_active: AtomicBool,
    stream_ready: AtomicBool,
    stream_failed: AtomicBool,
    reopening: AtomicBool,
    last_error: Mutex<Option<String>>,
    last_reopen_at: Mutex<Option<Instant>>,
    mixer: Mutex<Option<Arc<Mutex<Mixer>>>>,
    waker: Mutex<Option<Waker>>,
}

impl AudioShared {
    fn new(want_active: bool) -> Self {
        Self {
            want_active: AtomicBool::new(want_active),
            stream_ready: AtomicBool::new(false),
            stream_failed: AtomicBool::new(false),
            reopening: AtomicBool::new(false),
            last_error: Mutex::new(None),
            last_reopen_at: Mutex::new(None),
            mixer: Mutex::new(None),
            waker: Mutex::new(None),
        }
    }

    fn wake(&self) {
        if let Ok(guard) = self.waker.lock()
            && let Some(w) = guard.as_ref()
        {
            w();
        }
    }

    fn set_error(&self, msg: String) {
        self.stream_failed.store(true, Ordering::Release);
        self.stream_ready.store(false, Ordering::Release);
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = Some(msg);
        }
    }

    fn mark_ready(&self) {
        self.stream_failed.store(false, Ordering::Release);
        self.stream_ready.store(true, Ordering::Release);
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = None;
        }
    }

    fn clear_mixer(&self) {
        if let Ok(mut guard) = self.mixer.lock() {
            *guard = None;
        }
    }

    fn clear_status(&self) {
        self.stream_failed.store(false, Ordering::Release);
        self.stream_ready.store(false, Ordering::Release);
        if let Ok(mut guard) = self.last_error.lock() {
            *guard = None;
        }
        if let Ok(mut guard) = self.last_reopen_at.lock() {
            *guard = None;
        }
    }

    fn status_message(&self, pack: &str) -> Option<String> {
        if pack == "off" {
            return None;
        }
        if let Ok(guard) = self.last_error.lock()
            && let Some(msg) = guard.as_ref()
        {
            return Some(msg.clone());
        }
        if self.reopening.load(Ordering::Acquire) {
            return None;
        }
        if !self.stream_ready.load(Ordering::Acquire) || self.stream_failed.load(Ordering::Acquire)
        {
            return Some(crate::i18n::t("Audio output unavailable").to_owned());
        }
        None
    }

    fn begin_reopen(&self, force: bool, now: Instant) -> bool {
        if !self.want_active.load(Ordering::Acquire) || self.reopening.load(Ordering::Acquire) {
            return false;
        }
        let has_stream = self.stream_ready.load(Ordering::Acquire);
        let failed = self.stream_failed.load(Ordering::Acquire);
        let Ok(mut last_guard) = self.last_reopen_at.lock() else {
            return false;
        };
        let allowed = if force {
            !has_stream || failed
        } else {
            should_reopen_stream(true, has_stream, failed, *last_guard, now)
        };
        if !allowed {
            return false;
        }
        if self
            .reopening
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return false;
        }
        *last_guard = Some(now);
        true
    }
}

fn open_output_stream(shared: Arc<AudioShared>) -> Result<(Stream, Arc<Mutex<Mixer>>), String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| crate::i18n::t("No audio output device available").to_owned())?;
    let supported = device.default_output_config().map_err(|e| {
        crate::i18n::tf("Audio output config unavailable: {e}").replace("{e}", &e.to_string())
    })?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let channels = config.channels as usize;
    let out_rate = config.sample_rate as f32;

    let mixer = Arc::new(Mutex::new(Mixer::new(out_rate)));
    let cb_mixer = Arc::clone(&mixer);
    let err_shared = Arc::clone(&shared);
    let err_fn = move |err: cpal::Error| {
        err_shared.set_error(
            crate::i18n::tf("Audio stream error: {err}").replace("{err}", &err.to_string()),
        );
        err_shared.wake();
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
        other => {
            return Err(
                crate::i18n::tf("Unsupported audio sample format: {other:?}")
                    .replace("{other:?}", &format!("{other:?}")),
            );
        }
    }
    .map_err(|e| {
        crate::i18n::tf("Failed to open audio stream: {e}").replace("{e}", &e.to_string())
    })?;

    stream.play().map_err(|e| {
        crate::i18n::tf("Failed to start audio stream: {e}").replace("{e}", &e.to_string())
    })?;
    Ok((stream, mixer))
}

fn spawn_audio_worker(shared: Arc<AudioShared>) -> Sender<AudioCmd> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        // Keep the cpal::Stream confined to this worker thread so UI keystrokes never block
        // and platforms where Stream is !Send stay safe.
        let mut active_stream: Option<Stream> = None;
        while let Ok(cmd) = rx.recv() {
            match cmd {
                AudioCmd::Close => {
                    if shared.want_active.load(Ordering::Acquire) {
                        continue;
                    }
                    drop(active_stream.take());
                    shared.clear_mixer();
                    shared.clear_status();
                    shared.reopening.store(false, Ordering::Release);
                    shared.wake();
                }
                AudioCmd::Reopen => {
                    if !shared.want_active.load(Ordering::Acquire) {
                        shared.reopening.store(false, Ordering::Release);
                        continue;
                    }
                    // Drop the broken stream before reopening so the audio backend releases it cleanly.
                    drop(active_stream.take());
                    shared.clear_mixer();
                    match open_output_stream(Arc::clone(&shared)) {
                        Ok((stream, mixer)) => {
                            if !shared.want_active.load(Ordering::Acquire) {
                                drop(stream);
                                shared.clear_mixer();
                                shared.clear_status();
                            } else {
                                if let Ok(mut guard) = shared.mixer.lock() {
                                    *guard = Some(mixer);
                                }
                                active_stream = Some(stream);
                                shared.mark_ready();
                            }
                        }
                        Err(err) => {
                            if shared.want_active.load(Ordering::Acquire) {
                                shared.set_error(err);
                            }
                        }
                    }
                    shared.reopening.store(false, Ordering::Release);
                    shared.wake();
                }
            }
        }
    });
    tx
}

pub struct SoundManager {
    pub pack: String,
    pub volume: f64,
    shared: Arc<AudioShared>,
    tx: Sender<AudioCmd>,
}

impl SoundManager {
    pub fn new(pack: String, volume: f64) -> Self {
        let want_active = pack != "off";
        let shared = Arc::new(AudioShared::new(want_active));
        let tx = spawn_audio_worker(Arc::clone(&shared));
        let mgr = Self {
            pack,
            volume: volume.clamp(0.0, 1.0),
            shared,
            tx,
        };
        if want_active {
            mgr.request_reopen(true);
        }
        mgr
    }

    pub fn set_waker(&mut self, waker: Waker) {
        if let Ok(mut guard) = self.shared.waker.lock() {
            *guard = Some(waker);
        }
    }

    pub fn set_pack(&mut self, pack: &str) {
        self.pack = pack.to_owned();
        if self.pack == "off" {
            self.shared.want_active.store(false, Ordering::Release);
            self.shared.clear_mixer();
            self.shared.clear_status();
            let _ = self.tx.send(AudioCmd::Close);
        } else {
            self.shared.want_active.store(true, Ordering::Release);
            self.request_reopen(true);
        }
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn status_message(&self) -> Option<String> {
        self.shared.status_message(&self.pack)
    }

    fn request_reopen(&self, force: bool) {
        if self.shared.begin_reopen(force, Instant::now())
            && self.tx.send(AudioCmd::Reopen).is_err()
        {
            self.shared.reopening.store(false, Ordering::Release);
        }
    }

    pub fn play_click(&mut self) {
        if self.pack == "off" || self.volume <= 0.001 {
            return;
        }
        if !self.shared.stream_ready.load(Ordering::Acquire)
            || self.shared.stream_failed.load(Ordering::Acquire)
        {
            self.request_reopen(false);
            return;
        }
        if let Ok(slot) = self.shared.mixer.try_lock()
            && let Some(mixer) = slot.as_ref()
            && let Ok(mut guard) = mixer.try_lock()
        {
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
        assert!(cache.rubber_keys.get().is_none());

        let nk = cache.get("nk_creams");
        assert_eq!(nk.len(), NK_CREAMS.len());
        assert!(cache.nk_creams.get().is_some());
        assert!(cache.akko_lavenders.get().is_none());
        assert!(cache.rubber_keys.get().is_none());

        let akko = cache.get("akko_lavenders");
        assert_eq!(akko.len(), AKKO_LAVENDERS.len());
        assert!(cache.akko_lavenders.get().is_some());
        assert!(cache.rubber_keys.get().is_none());

        let rubber = cache.get("rubber_keys");
        assert_eq!(rubber.len(), RUBBER_KEYS.len());
        assert!(cache.rubber_keys.get().is_some());
    }

    #[test]
    fn embedded_wavs_should_parse_cleanly() {
        let p = packs();
        let nk = p.get("nk_creams");
        let akko = p.get("akko_lavenders");
        let rubber = p.get("rubber_keys");
        assert_eq!(nk.len(), NK_CREAMS.len());
        assert_eq!(akko.len(), AKKO_LAVENDERS.len());
        assert_eq!(rubber.len(), RUBBER_KEYS.len());
        for s in nk.iter().chain(akko.iter()).chain(rubber.iter()) {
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

    #[test]
    fn audio_status_should_reflect_failure_and_clear_on_recovery() {
        let shared = AudioShared::new(false);
        shared.reopening.store(true, Ordering::Release);
        assert_eq!(shared.status_message("nk_creams"), None);

        shared.set_error(crate::i18n::t("No audio output device available").to_owned());
        shared.reopening.store(false, Ordering::Release);
        assert_eq!(
            shared.status_message("nk_creams").as_deref(),
            Some(crate::i18n::t("No audio output device available"))
        );

        // Retry after failure keeps reporting the failure until recovery succeeds.
        shared.reopening.store(true, Ordering::Release);
        assert_eq!(
            shared.status_message("nk_creams").as_deref(),
            Some(crate::i18n::t("No audio output device available"))
        );

        // Disabling sound hides audio errors immediately.
        assert_eq!(shared.status_message("off"), None);

        // Recovery clears error and failed flag.
        shared.mark_ready();
        shared.reopening.store(false, Ordering::Release);
        assert_eq!(shared.status_message("nk_creams"), None);
    }

    #[test]
    fn request_reopen_should_skip_while_in_flight_or_in_cooldown() {
        let shared = AudioShared::new(true);
        let t0 = Instant::now();
        assert!(shared.begin_reopen(false, t0));
        assert!(shared.reopening.load(Ordering::Acquire));
        assert!(!shared.begin_reopen(false, t0 + REOPEN_COOLDOWN));
        shared.reopening.store(false, Ordering::Release);
        shared.set_error("boom".to_owned());
        assert!(!shared.begin_reopen(false, t0 + Duration::from_millis(200)));
        assert!(shared.begin_reopen(false, t0 + REOPEN_COOLDOWN));
    }
}
