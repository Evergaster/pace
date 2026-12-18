use std::ffi::CString;
use std::sync::OnceLock;

unsafe extern "C" {
    fn pace_sound_register_wav(pack_name: *const std::ffi::c_char, wav_bytes: *const u8, len: usize);
    fn pace_sound_backend_init();
    fn pace_sound_backend_cleanup();
    fn pace_sound_backend_play_click(pack_name: *const std::ffi::c_char, volume: f64);
}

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

static SAMPLES_REGISTERED: OnceLock<()> = OnceLock::new();

fn ensure_samples_registered() {
    SAMPLES_REGISTERED.get_or_init(|| {
        let nk = c"nk_creams";
        for wav in NK_CREAMS {
            // SAFETY: `nk` is static NUL-terminated and `wav` points to valid embedded bytes.
            unsafe { pace_sound_register_wav(nk.as_ptr(), wav.as_ptr(), wav.len()) };
        }
        let akko = c"akko_lavenders";
        for wav in AKKO_LAVENDERS {
            // SAFETY: `akko` is static NUL-terminated and `wav` points to valid embedded bytes.
            unsafe { pace_sound_register_wav(akko.as_ptr(), wav.as_ptr(), wav.len()) };
        }
    });
}

pub struct SoundManager {
    pub pack: String,
    pub volume: f64,
    active: bool,
}

impl SoundManager {
    pub fn new(pack: String, volume: f64) -> Self {
        let mut mgr = Self {
            pack,
            volume: volume.clamp(0.0, 1.0),
            active: false,
        };
        mgr.sync_backend();
        mgr
    }

    pub fn set_pack(&mut self, pack: &str) {
        self.pack = pack.to_owned();
        self.sync_backend();
    }

    pub fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    fn sync_backend(&mut self) {
        let want_active = self.pack != "off";
        if want_active && !self.active {
            ensure_samples_registered();
            // SAFETY: Single-owner initialization guarded by backend's null check.
            unsafe { pace_sound_backend_init() };
            self.active = true;
        } else if !want_active && self.active {
            // SAFETY: Stops and tears down the threaded PulseAudio mainloop cleanly.
            unsafe { pace_sound_backend_cleanup() };
            self.active = false;
        }
    }

    pub fn play_click(&self) {
        if !self.active || self.pack == "off" || self.volume <= 0.001 {
            return;
        }
        let Ok(c_pack) = CString::new(self.pack.as_str()) else {
            return;
        };
        // SAFETY: `c_pack` is NUL-terminated for the duration of the call and backend locks internally.
        unsafe { pace_sound_backend_play_click(c_pack.as_ptr(), self.volume) };
    }
}

impl Drop for SoundManager {
    fn drop(&mut self) {
        if self.active {
            // SAFETY: Releases PulseAudio resources on app exit.
            unsafe { pace_sound_backend_cleanup() };
            self.active = false;
        }
    }
}
