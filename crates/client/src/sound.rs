//! Sound effects: the original `.WA2` files (plain WAV), built in.
//!
//! A `sound` or `sounds` folder next to the program (any capitalisation,
//! `.wa2` or `.wav`) overrides single sounds, like ship packs do for
//! pictures.
//!
//! Safety: the audio library stops the whole game if it is handed a file
//! it cannot read, so every file is first checked and converted here to the
//! simplest form (16-bit, stereo, 44 100 Hz, which is what the library plays
//! internally anyway). A file that is not a plain PCM WAV is ignored and the
//! built-in sound is used instead. With no sound device the game simply
//! runs silently (the library opens the device on its own thread).

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};
use std::path::PathBuf;

/// Every original sound, by file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Alarm,
    Antiwarp,
    Bomb1,
    Bomb2,
    Bomb3,
    Bounce,
    Burst,
    Cloak,
    Decoy,
    Ebomb1,
    Ebomb2,
    Ebomb3,
    EbombEx,
    Explode0,
    Explode1,
    Explode2,
    Gun1,
    Gun2,
    Gun3,
    Hum,
    MultiOff,
    MultiOn,
    Off,
    Prize,
    Repel,
    Rocket1,
    Rocket2,
    Stealth,
    Thrust,
    Wall,
    Warp,
    WarpPoint,
    XRadar,
}

macro_rules! sounds {
    ($($sfx:ident => $file:literal),* $(,)?) => {
        impl Sfx {
            pub const ALL: &'static [Sfx] = &[$(Sfx::$sfx),*];

            /// Original file name, e.g. `THRUST.WA2`.
            pub fn file_name(self) -> &'static str {
                match self { $(Sfx::$sfx => $file),* }
            }

            fn built_in(self) -> &'static [u8] {
                match self {
                    $(Sfx::$sfx => include_bytes!(concat!("../../../assets/sounds/", $file))),*
                }
            }
        }
    };
}

sounds! {
    Alarm => "ALARM.WA2",
    Antiwarp => "ANTIWARP.WA2",
    Bomb1 => "BOMB1.WA2",
    Bomb2 => "BOMB2.WA2",
    Bomb3 => "BOMB3.WA2",
    Bounce => "BOUNCE.WA2",
    Burst => "BURST.WA2",
    Cloak => "CLOAK.WA2",
    Decoy => "DECOY.WA2",
    Ebomb1 => "EBOMB1.WA2",
    Ebomb2 => "EBOMB2.WA2",
    Ebomb3 => "EBOMB3.WA2",
    EbombEx => "EBOMBEX.WA2",
    Explode0 => "EXPLODE0.WA2",
    Explode1 => "EXPLODE1.WA2",
    Explode2 => "EXPLODE2.WA2",
    Gun1 => "GUN1.WA2",
    Gun2 => "GUN2.WA2",
    Gun3 => "GUN3.WA2",
    Hum => "HUM.WA2",
    MultiOff => "MULTIOFF.WA2",
    MultiOn => "MULTION.WA2",
    Off => "OFF.WA2",
    Prize => "PRIZE.WA2",
    Repel => "REPEL.WA2",
    Rocket1 => "ROCKET1.WA2",
    Rocket2 => "ROCKET2.WA2",
    Stealth => "STEALTH.WA2",
    Thrust => "THRUST.WA2",
    Wall => "WALL.WA2",
    Warp => "WARP.WA2",
    WarpPoint => "WARPPNT.WA2",
    XRadar => "XRADAR.WA2",
}

/// Decoded sound samples.
#[derive(Debug, PartialEq)]
pub struct Pcm {
    pub rate: u32,
    pub channels: u16,
    /// Interleaved 16-bit samples.
    pub samples: Vec<i16>,
}

fn u16_at(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}

fn u32_at(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// Read a plain PCM WAV (8-bit unsigned or 16-bit signed, mono or stereo,
/// any rate). Returns `None` for anything else or a damaged file. A data
/// chunk that claims more bytes than the file holds is cut to what is
/// there (old tools often wrote wrong lengths).
pub fn decode_wav(b: &[u8]) -> Option<Pcm> {
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let mut i = 12;
    let mut format: Option<(u16, u16, u32, u16)> = None;
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let len = u32_at(b, i + 4)? as usize;
        let body = i + 8;
        if id == b"fmt " {
            format = Some((
                u16_at(b, body)?,
                u16_at(b, body + 2)?,
                u32_at(b, body + 4)?,
                u16_at(b, body + 14)?,
            ));
        } else if id == b"data" {
            let (tag, channels, rate, bits) = format?;
            if tag != 1 || !(1..=2).contains(&channels) || !(4000..=96_000).contains(&rate) {
                return None;
            }
            let data = &b[body..(body + len).min(b.len())];
            let samples: Vec<i16> = match bits {
                8 => data.iter().map(|&s| (s as i16 - 128) << 8).collect(),
                16 => data
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| i16::from_le_bytes(*c))
                    .collect(),
                _ => return None,
            };
            if samples.len() < channels as usize {
                return None;
            }
            return Some(Pcm {
                rate,
                channels,
                samples,
            });
        }
        // Chunks are padded to an even length.
        i = body.checked_add(len)?.checked_add(len & 1)?;
    }
    None
}

/// Output rate of the audio library.
const OUT_RATE: u32 = 44_100;

/// Re-encode as a 16-bit stereo 44 100 Hz WAV. Each output sample takes
/// the nearest earlier input sample (no smoothing, so the 1990s sounds keep
/// their original grit; for the 22 050 Hz originals this just repeats each
/// sample twice).
pub fn encode_wav(pcm: &Pcm) -> Vec<u8> {
    let ch = pcm.channels as usize;
    let frames_in = pcm.samples.len() / ch;
    let frames_out = (frames_in as u64 * OUT_RATE as u64 / pcm.rate as u64) as usize;
    let mut out = Vec::with_capacity(44 + frames_out * 4);
    let data_len = (frames_out * 4) as u32;
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&2u16.to_le_bytes()); // stereo
    out.extend_from_slice(&OUT_RATE.to_le_bytes());
    out.extend_from_slice(&(OUT_RATE * 4).to_le_bytes());
    out.extend_from_slice(&4u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for f in 0..frames_out {
        let src = (f as u64 * pcm.rate as u64 / OUT_RATE as u64) as usize;
        let left = pcm.samples[src * ch];
        let right = pcm.samples[src * ch + ch - 1];
        out.extend_from_slice(&left.to_le_bytes());
        out.extend_from_slice(&right.to_le_bytes());
    }
    out
}

/// Folders searched for replacement sounds.
fn sound_folders() -> Vec<PathBuf> {
    let mut bases = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            bases.push(dir.to_path_buf());
        }
    }
    bases.push(PathBuf::from("."));
    bases
        .iter()
        .flat_map(|b| [b.join("sound"), b.join("sounds")])
        .collect()
}

/// A replacement file for `sfx`, if one exists and can be read.
fn replacement(folders: &[PathBuf], sfx: Sfx) -> Option<Pcm> {
    let stem = sfx.file_name().trim_end_matches(".WA2").to_lowercase();
    for folder in folders {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name == format!("{stem}.wa2") || name == format!("{stem}.wav") {
                if let Some(pcm) = std::fs::read(entry.path())
                    .ok()
                    .and_then(|b| decode_wav(&b))
                {
                    return Some(pcm);
                }
            }
        }
    }
    None
}

/// The loaded sounds.
pub struct Sounds {
    loaded: Vec<(Sfx, Sound)>,
    /// Sounds currently playing in a loop.
    looping: Vec<Sfx>,
    /// 0.0 to 1.0.
    pub volume: f32,
    /// Developer option SSR_NO_SOUND: load nothing (screenshots, tests).
    enabled: bool,
}

impl Sounds {
    pub async fn load() -> Self {
        let enabled = std::env::var("SSR_NO_SOUND").is_err();
        let mut loaded = Vec::new();
        if enabled {
            let folders = sound_folders();
            for &sfx in Sfx::ALL {
                let pcm = replacement(&folders, sfx).or_else(|| decode_wav(sfx.built_in()));
                let Some(pcm) = pcm else { continue };
                if let Ok(sound) = load_sound_from_bytes(&encode_wav(&pcm)).await {
                    loaded.push((sfx, sound));
                }
            }
        }
        Self {
            loaded,
            looping: Vec::new(),
            volume: 1.0,
            enabled,
        }
    }

    fn get(&self, sfx: Sfx) -> Option<&Sound> {
        self.loaded.iter().find(|(s, _)| *s == sfx).map(|(_, s)| s)
    }

    /// Play once.
    pub fn play(&self, sfx: Sfx) {
        if let Some(sound) = self.get(sfx) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: self.volume,
                },
            );
        }
    }

    /// Keep `sfx` playing in a loop while `on` is true (call every frame).
    pub fn hold(&mut self, sfx: Sfx, on: bool) {
        let playing = self.looping.contains(&sfx);
        if on == playing || !self.enabled {
            return;
        }
        let Some(sound) = self.get(sfx) else { return };
        if on {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: self.volume,
                },
            );
            self.looping.push(sfx);
        } else {
            stop_sound(sound);
            self.looping.retain(|s| *s != sfx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_original_sound_decodes() {
        assert_eq!(Sfx::ALL.len(), 33);
        for &sfx in Sfx::ALL {
            let pcm = decode_wav(sfx.built_in()).unwrap_or_else(|| panic!("{sfx:?}"));
            // All 22 050 Hz mono, except GUN3 and HUM (11 025 Hz) and
            // WARPPNT (8000 Hz).
            let rate = match sfx {
                Sfx::Gun3 | Sfx::Hum => 11_025,
                Sfx::WarpPoint => 8_000,
                _ => 22_050,
            };
            assert_eq!((pcm.rate, pcm.channels), (rate, 1), "{sfx:?}");
            assert!(!pcm.samples.is_empty());
            // And re-encodes into something that decodes again: stereo and
            // 44 100 Hz, so the same length in time.
            let again = decode_wav(&encode_wav(&pcm)).unwrap();
            assert_eq!((again.rate, again.channels), (44_100, 2));
            let frames = pcm.samples.len() * 44_100 / rate as usize;
            assert_eq!(again.samples.len(), frames * 2);
        }
    }

    #[test]
    fn eight_bit_samples_are_centred() {
        let mut wav = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        wav.extend_from_slice(&16u32.to_le_bytes());
        for v in [1u16, 1] {
            wav.extend_from_slice(&v.to_le_bytes());
        }
        wav.extend_from_slice(&22_050u32.to_le_bytes());
        wav.extend_from_slice(&22_050u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&100u32.to_le_bytes()); // claims more than there is
        wav.extend_from_slice(&[128, 255, 0]);
        let pcm = decode_wav(&wav).unwrap();
        assert_eq!(pcm.samples, vec![0, 127 << 8, -128 << 8]);
        // Nearest-sample: each 22 050 Hz sample appears twice per channel.
        let out = decode_wav(&encode_wav(&pcm)).unwrap();
        assert_eq!(
            &out.samples[..8],
            &[0, 0, 0, 0, 127 << 8, 127 << 8, 127 << 8, 127 << 8]
        );
    }

    #[test]
    fn damaged_files_are_refused_not_crashed_on() {
        let good = Sfx::Thrust.built_in();
        for cut in [0, 3, 11, 20, 36, 43] {
            assert!(decode_wav(&good[..cut]).is_none(), "cut {cut}");
        }
        assert!(decode_wav(b"not a sound file at all").is_none());
        let mut weird = good.to_vec();
        weird[20] = 3; // floating-point format: not supported
        assert!(decode_wav(&weird).is_none());
        let mut huge_chunk = good.to_vec();
        huge_chunk[16..20].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(decode_wav(&huge_chunk).is_none());
    }
}
