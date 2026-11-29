//! Sound effects: the Continuum sound set (`.wa2` = plain WAV), built in.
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

use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use std::path::PathBuf;

/// Every original sound, by file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Sfx {
    Alarm,
    Antiwarp,
    ArenaEnter,
    BallBounce,
    Bomb1,
    Bomb2,
    Bomb3,
    Bomb4,
    Bong1,
    Bong10,
    Bong11,
    Bong12,
    Bong13,
    Bong14,
    Bong15,
    Bong16,
    Bong17,
    Bong18,
    Bong19,
    Bong2,
    Bong20,
    Bong21,
    Bong22,
    Bong23,
    Bong24,
    Bong25,
    Bong26,
    Bong3,
    Bong4,
    Bong5,
    Bong6,
    Bong7,
    Bong8,
    Bong9,
    Bounce,
    Burst,
    Catch,
    Cloak,
    Decoy,
    Ebomb1,
    Ebomb2,
    Ebomb3,
    Ebomb4,
    EbombEx,
    Explode0,
    Explode1,
    Explode2,
    Flag,
    Goal,
    Gun1,
    Gun2,
    Gun3,
    Gun4,
    Hum,
    Mine1,
    Mine2,
    Mine3,
    Mine4,
    MultiOff,
    MultiOn,
    Off,
    Prize,
    Repel,
    Reverse,
    Rocket1,
    Rocket2,
    Stealth,
    Thor,
    Throw,
    Thrust,
    Victory,
    VictoryLong,
    Wall,
    Warp,
    WarpPoint,
    XRadar,
}

macro_rules! sounds {
    ($($sfx:ident => $file:literal),* $(,)?) => {
        impl Sfx {
            pub const ALL: &'static [Sfx] = &[$(Sfx::$sfx),*];

            /// Original file name, e.g. `thrust.wa2`.
            pub fn file_name(self) -> &'static str {
                match self { $(Sfx::$sfx => $file),* }
            }

            /// File name without its extension, e.g. `thrust` (used by
            /// `?sound NAME` and to find replacements).
            pub fn stem(self) -> &'static str {
                let f = self.file_name();
                &f[..f.rfind('.').unwrap_or(f.len())]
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
    Alarm => "alarm.wa2",
    Antiwarp => "antiwarp.wa2",
    ArenaEnter => "arena-enter.wav",
    BallBounce => "ballbnc.wa2",
    Bomb1 => "bomb1.wa2",
    Bomb2 => "bomb2.wa2",
    Bomb3 => "bomb3.wa2",
    Bomb4 => "bomb4.wa2",
    Bong1 => "bong1.wa2",
    Bong10 => "bong10.wa2",
    Bong11 => "bong11.wa2",
    Bong12 => "bong12.wa2",
    Bong13 => "bong13.wa2",
    Bong14 => "bong14.wa2",
    Bong15 => "bong15.wa2",
    Bong16 => "bong16.wa2",
    Bong17 => "bong17.wa2",
    Bong18 => "bong18.wa2",
    Bong19 => "bong19.wa2",
    Bong2 => "bong2.wa2",
    Bong20 => "bong20.wa2",
    Bong21 => "bong21.wa2",
    Bong22 => "bong22.wa2",
    Bong23 => "bong23.wa2",
    Bong24 => "bong24.wa2",
    Bong25 => "bong25.wa2",
    Bong26 => "bong26.wa2",
    Bong3 => "bong3.wa2",
    Bong4 => "bong4.wa2",
    Bong5 => "bong5.wa2",
    Bong6 => "bong6.wa2",
    Bong7 => "bong7.wa2",
    Bong8 => "bong8.wa2",
    Bong9 => "bong9.wa2",
    Bounce => "bounce.wa2",
    Burst => "burst.wa2",
    Catch => "catch.wa2",
    Cloak => "cloak.wa2",
    Decoy => "decoy.wa2",
    Ebomb1 => "ebomb1.wa2",
    Ebomb2 => "ebomb2.wa2",
    Ebomb3 => "ebomb3.wa2",
    Ebomb4 => "ebomb4.wa2",
    EbombEx => "ebombex.wa2",
    Explode0 => "explode0.wa2",
    Explode1 => "explode1.wa2",
    Explode2 => "explode2.wa2",
    Flag => "flag.wa2",
    Goal => "goal.wa2",
    Gun1 => "gun1.wa2",
    Gun2 => "gun2.wa2",
    Gun3 => "gun3.wa2",
    Gun4 => "gun4.wa2",
    Hum => "hum.wa2",
    Mine1 => "mine1.wa2",
    Mine2 => "mine2.wa2",
    Mine3 => "mine3.wa2",
    Mine4 => "mine4.wa2",
    MultiOff => "multioff.wa2",
    MultiOn => "multion.wa2",
    Off => "off.wa2",
    Prize => "prize.wa2",
    Repel => "repel.wa2",
    Reverse => "rev.wa2",
    Rocket1 => "rocket1.wa2",
    Rocket2 => "rocket2.wa2",
    Stealth => "stealth.wa2",
    Thor => "thor.wa2",
    Throw => "throw.wa2",
    Thrust => "thrust.wa2",
    Victory => "victory.wa2",
    VictoryLong => "victoryl.wa2",
    Wall => "wall.wa2",
    Warp => "warp.wa2",
    WarpPoint => "warppnt.wa2",
    XRadar => "xradar.wa2",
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
    let stem = sfx.stem().to_lowercase();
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
    /// 0.0 to 1.0.
    pub volume: f32,
}

impl Sounds {
    pub async fn load() -> Self {
        // Developer option SSR_NO_SOUND: load nothing.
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
            volume: 1.0,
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
}

/// Which way the engine is pushing this frame (for the engine sound).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Thrust {
    None,
    Forward,
    Reverse,
}

impl Thrust {
    /// From the keys held. Reverse wins when both are held; nothing while
    /// the engines are shut down (as zubspace decides it).
    pub fn from_keys(forward: bool, backward: bool, engines_off: bool) -> Self {
        if engines_off {
            Thrust::None
        } else if backward {
            Thrust::Reverse
        } else if forward {
            Thrust::Forward
        } else {
            Thrust::None
        }
    }
}

/// The engine sound, following zubspace (`thrust_sound_transition`):
/// `thrust` plays once when forward thrust starts, `rev` once when reverse
/// thrust starts or the direction changes, and either replays when the
/// afterburner comes on while thrusting. Nothing repeats while held.
#[derive(Default)]
pub struct EngineSound {
    started: bool,
    reversing: bool,
    afterburning: bool,
}

impl EngineSound {
    /// Call once per frame; returns the sound to play, if any.
    pub fn update(&mut self, thrust: Thrust, afterburning: bool) -> Option<Sfx> {
        let reversing = match thrust {
            Thrust::None => {
                *self = Self::default();
                return None;
            }
            Thrust::Forward => false,
            Thrust::Reverse => true,
        };
        let direction_changed = self.started && self.reversing != reversing;
        let afterburner_started = afterburning && (!self.started || !self.afterburning);
        let play = !self.started || direction_changed || afterburner_started;
        self.started = true;
        self.reversing = reversing;
        self.afterburning = afterburning;
        play.then_some(if reversing { Sfx::Reverse } else { Sfx::Thrust })
    }
}

/// The low-energy alarm, following zubspace: while the ship is alive with
/// energy below a quarter of its maximum, `alarm` sounds at once and then
/// every 1.2 seconds (120 ticks).
#[derive(Default)]
pub struct EnergyAlarm {
    wait_ticks: u32,
}

impl EnergyAlarm {
    pub const INTERVAL_TICKS: u32 = 120;

    /// Call once per frame with the ticks that ran; returns true to beep.
    pub fn update(&mut self, ticks: u32, energy: u32, max_energy: u32, alive: bool) -> bool {
        let low = alive && max_energy > 0 && (energy as u64) * 4 < max_energy as u64;
        if !low {
            self.wait_ticks = 0;
            return false;
        }
        self.wait_ticks = self.wait_ticks.saturating_sub(ticks);
        if self.wait_ticks > 0 {
            return false;
        }
        self.wait_ticks = Self::INTERVAL_TICKS;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_original_sound_decodes() {
        assert_eq!(Sfx::ALL.len(), 76);
        for &sfx in Sfx::ALL {
            let pcm = decode_wav(sfx.built_in()).unwrap_or_else(|| panic!("{sfx:?}"));
            // All 22 050 Hz mono, except a few chat "bongs" at 11 025 Hz.
            let rate = match sfx {
                Sfx::Bong3
                | Sfx::Bong4
                | Sfx::Bong5
                | Sfx::Bong6
                | Sfx::Bong7
                | Sfx::Bong8
                | Sfx::Bong24 => 11_025,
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
        assert_eq!(Sfx::Reverse.stem(), "rev");
        assert_eq!(Sfx::ArenaEnter.file_name(), "arena-enter.wav");
    }

    #[test]
    fn engine_sound_plays_on_changes_only() {
        let mut e = EngineSound::default();
        use Thrust::*;
        assert_eq!(e.update(None, false), Option::None);
        assert_eq!(e.update(Forward, false), Some(Sfx::Thrust)); // starts
        assert_eq!(e.update(Forward, false), Option::None); // held: quiet
        assert_eq!(e.update(Forward, true), Some(Sfx::Thrust)); // afterburner on
        assert_eq!(e.update(Forward, true), Option::None);
        assert_eq!(e.update(Forward, false), Option::None); // afterburner off
        assert_eq!(e.update(Reverse, false), Some(Sfx::Reverse)); // turned round
        assert_eq!(e.update(None, false), Option::None); // let go
        assert_eq!(e.update(Reverse, true), Some(Sfx::Reverse)); // starts again
        assert_eq!(Thrust::from_keys(true, true, false), Reverse);
        assert_eq!(Thrust::from_keys(true, false, true), None);
    }

    #[test]
    fn alarm_beeps_every_120_ticks_below_a_quarter() {
        let mut a = EnergyAlarm::default();
        let max = 1_000_000;
        assert!(!a.update(1, 250_000, max, true)); // exactly 25%: fine
        assert!(a.update(1, 249_999, max, true)); // below: at once
        let mut beeps = 0;
        for _ in 0..240 {
            if a.update(1, 100_000, max, true) {
                beeps += 1;
            }
        }
        assert_eq!(beeps, 2); // after 120 and 240 ticks
        assert!(!a.update(1, 100_000, max, false)); // dead: quiet
        assert!(a.update(1, 100_000, max, true)); // and starts afresh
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
