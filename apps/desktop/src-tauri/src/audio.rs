const WAV_HEADER_LEN: usize = 44;
const COOLDOWN_MS: u64 = 160;

fn sound_bytes(action: &str) -> Option<&'static [u8]> {
    match action {
        "both" => Some(include_bytes!("../../../../assets/both.wav")),
        "drool" => Some(include_bytes!("../../../../assets/purr.wav")),
        "fall" => Some(include_bytes!("../../../../assets/fall.wav")),
        "feed" => Some(include_bytes!("../../../../assets/purr.wav")),
        "groom" => Some(include_bytes!("../../../../assets/purr.wav")),
        "left" => Some(include_bytes!("../../../../assets/left.wav")),
        "meow" => Some(include_bytes!("../../../../assets/meow.wav")),
        "pounce" => Some(include_bytes!("../../../../assets/both.wav")),
        "purr" => Some(include_bytes!("../../../../assets/purr.wav")),
        "right" => Some(include_bytes!("../../../../assets/right.wav")),
        "roll" => Some(include_bytes!("../../../../assets/roll.wav")),
        "stretch" => Some(include_bytes!("../../../../assets/stretch.wav")),
        "wake" => Some(include_bytes!("../../../../assets/wake.wav")),
        _ => None,
    }
}

pub fn scale_wav_pcm16(raw: &[u8], volume_pct: u8) -> Vec<u8> {
    let mut out = raw.to_vec();
    let pct = volume_pct.min(100) as i32;
    if pct == 100 || out.len() <= WAV_HEADER_LEN {
        return out;
    }
    for chunk in out[WAV_HEADER_LEN..].chunks_exact_mut(2) {
        let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
        let scaled = ((sample as i32) * pct / 100).clamp(i16::MIN as i32, i16::MAX as i32) as i16;
        let bytes = scaled.to_le_bytes();
        chunk[0] = bytes[0];
        chunk[1] = bytes[1];
    }
    out
}

pub struct SoundPlayer {
    last_played_ms: u64,
    has_played: bool,
    #[cfg(windows)]
    active_buffer: Option<Vec<u8>>,
}

impl SoundPlayer {
    pub fn new() -> Self {
        Self {
            last_played_ms: 0,
            has_played: false,
            #[cfg(windows)]
            active_buffer: None,
        }
    }

    pub fn play(&mut self, action: &str, now_ms: u64, volume_pct: u8, quiet: bool, force: bool) {
        if quiet || volume_pct == 0 {
            return;
        }
        if !force && self.has_played && now_ms.saturating_sub(self.last_played_ms) < COOLDOWN_MS {
            return;
        }
        let Some(raw) = sound_bytes(action) else {
            return;
        };
        let scaled = scale_wav_pcm16(raw, volume_pct);
        self.last_played_ms = now_ms;
        self.has_played = true;

        #[cfg(windows)]
        {
            use windows::core::PCWSTR;
            use windows::Win32::Media::Audio::{
                PlaySoundW, SND_ASYNC, SND_FLAGS, SND_MEMORY, SND_NODEFAULT,
            };
            // Stop any in-flight async playback before dropping or replacing the PCM buffer.
            unsafe {
                let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0));
            }
            let buf = self.active_buffer.insert(scaled);
            unsafe {
                let _ = PlaySoundW(
                    PCWSTR(buf.as_ptr() as *const u16),
                    None,
                    SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
                );
            }
        }
        #[cfg(not(windows))]
        {
            let _ = scaled;
        }
    }

    pub fn stop(&mut self) {
        #[cfg(windows)]
        {
            use windows::core::PCWSTR;
            use windows::Win32::Media::Audio::{PlaySoundW, SND_FLAGS};
            unsafe {
                let _ = PlaySoundW(PCWSTR::null(), None, SND_FLAGS(0));
            }
            self.active_buffer = None;
        }
    }
}

impl Drop for SoundPlayer {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_nine_wavs_embedded_with_valid_riff_header() {
        for name in [
            "both", "fall", "left", "meow", "purr", "right", "roll", "stretch", "wake",
        ] {
            let bytes = sound_bytes(name).unwrap_or_else(|| panic!("missing wav: {name}"));
            assert!(bytes.len() >= WAV_HEADER_LEN, "{name} too short");
            assert_eq!(&bytes[0..4], b"RIFF", "{name} missing RIFF header");
            assert_eq!(&bytes[8..12], b"WAVE", "{name} missing WAVE marker");
            assert_eq!(&bytes[36..40], b"data", "{name} missing data chunk");
        }
        assert!(sound_bytes("nonexistent").is_none());
    }

    #[test]
    fn scale_wav_pcm16_handles_0_50_100() {
        let raw = sound_bytes("meow").expect("meow wav");
        let full = scale_wav_pcm16(raw, 100);
        assert_eq!(full, raw);

        let zero = scale_wav_pcm16(raw, 0);
        assert_eq!(&zero[..WAV_HEADER_LEN], &raw[..WAV_HEADER_LEN]);
        assert!(zero[WAV_HEADER_LEN..].iter().all(|&b| b == 0));

        let half = scale_wav_pcm16(raw, 50);
        assert_eq!(&half[..WAV_HEADER_LEN], &raw[..WAV_HEADER_LEN]);
        for (orig, scaled) in raw[WAV_HEADER_LEN..]
            .chunks_exact(2)
            .zip(half[WAV_HEADER_LEN..].chunks_exact(2))
        {
            let o = i16::from_le_bytes([orig[0], orig[1]]);
            let s = i16::from_le_bytes([scaled[0], scaled[1]]);
            assert_eq!(s, ((o as i32) * 50 / 100) as i16);
        }
    }
}
