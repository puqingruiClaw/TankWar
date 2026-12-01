use crate::session::Cue;
use objc2::{AnyThread, rc::Retained};
use objc2_app_kit::NSSound;
use objc2_foundation::NSData;
use std::collections::HashMap;

const RATE: u32 = 22_050;

#[derive(Clone, Copy)]
enum Wave {
    Pulse,
    Triangle,
    Noise,
}

struct Tone {
    wave: Wave,
    start: f32,
    end: f32,
    offset: f32,
    seconds: f32,
    gain: f32,
}

impl Tone {
    fn note(wave: Wave, hz: f32, offset: f32, seconds: f32, gain: f32) -> Self {
        Self {
            wave,
            start: hz,
            end: hz,
            offset,
            seconds,
            gain,
        }
    }

    fn sweep(wave: Wave, start: f32, end: f32, seconds: f32, gain: f32) -> Self {
        Self {
            wave,
            start,
            end,
            offset: 0.0,
            seconds,
            gain,
        }
    }

    fn mix(&self, samples: &mut [f32]) {
        let rate = RATE as f32;
        let length = (self.seconds * rate).round() as usize;
        let mut phase = 0.0_f32;
        let mut noise = 137_u32;
        for (i, out) in samples
            .iter_mut()
            .skip((self.offset * rate).round() as usize)
            .take(length)
            .enumerate()
        {
            let t = i as f32 / length as f32;
            let hz = self.start + (self.end - self.start) * t;
            phase = (phase + hz / rate).fract();
            let signal = match self.wave {
                Wave::Pulse => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 1.0 - (4.0 * phase - 2.0).abs(),
                Wave::Noise => {
                    noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    (noise >> 8) as f32 / 8_388_608.0 - 1.0
                }
            };
            let attack = i as f32 / (0.003 * rate);
            let release = (length - 1 - i) as f32 / (0.03 * rate);
            *out += signal * self.gain * attack.min(release).min(1.0);
        }
    }
}

fn waveform(seconds: f32, tones: &[Tone]) -> Vec<u8> {
    let mut samples = vec![0.0_f32; (seconds * RATE as f32).ceil() as usize];
    for tone in tones {
        tone.mix(&mut samples);
    }
    // PCM RIFF/WAVE, 16-bit mono. NSSound copies the encoded data into its sound object.
    let bytes = (samples.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + bytes as usize);
    wav.extend(b"RIFF");
    wav.extend((36 + bytes).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16_u32.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(1_u16.to_le_bytes());
    wav.extend(RATE.to_le_bytes());
    wav.extend((RATE * 2).to_le_bytes());
    wav.extend(2_u16.to_le_bytes());
    wav.extend(16_u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend(bytes.to_le_bytes());
    for value in samples {
        wav.extend(((value.clamp(-1.0, 1.0) * i16::MAX as f32) as i16).to_le_bytes());
    }
    wav
}

fn arpeggio(wave: Wave, notes: &[f32], beat: f32, last: f32) -> Vec<u8> {
    let tones: Vec<_> = notes
        .iter()
        .enumerate()
        .map(|(i, &hz)| {
            let duration = if i + 1 == notes.len() { last } else { beat };
            Tone::note(wave, hz, i as f32 * beat, duration, 0.35)
        })
        .collect();
    waveform((notes.len() - 1) as f32 * beat + last + 0.02, &tones)
}

fn effect(cue: Cue) -> Vec<u8> {
    use Wave::{Noise, Pulse, Triangle};
    match cue {
        Cue::Shoot => waveform(0.08, &[Tone::sweep(Pulse, 660.0, 330.0, 0.06, 0.30)]),
        Cue::EnemyShoot => waveform(0.08, &[Tone::sweep(Pulse, 220.0, 110.0, 0.06, 0.25)]),
        Cue::Hit => waveform(0.14, &[Tone::note(Noise, 0.0, 0.0, 0.12, 0.35)]),
        Cue::Explosion => waveform(
            0.34,
            &[
                Tone::note(Noise, 0.0, 0.0, 0.32, 0.45),
                Tone::sweep(Pulse, 110.0, 40.0, 0.32, 0.25),
            ],
        ),
        Cue::Appear => arpeggio(Triangle, &[880.0, 1320.0, 880.0, 1320.0], 0.1, 0.08),
        Cue::Pickup => arpeggio(Triangle, &[660.0, 990.0, 1320.0], 0.1, 0.14),
        Cue::LifeLost => waveform(0.42, &[Tone::sweep(Pulse, 220.0, 55.0, 0.4, 0.35)]),
        Cue::StageClear => arpeggio(Pulse, &[523.0, 659.0, 784.0], 0.15, 0.22),
        Cue::GameOver => arpeggio(Pulse, &[392.0, 330.0, 262.0], 0.20, 0.28),
        Cue::Complete => arpeggio(Pulse, &[523.0, 659.0, 784.0, 988.0, 1319.0], 0.14, 0.28),
        Cue::MenuMove => waveform(0.04, &[Tone::note(Pulse, 440.0, 0.0, 0.02, 0.2)]),
        Cue::MenuSelect => waveform(0.06, &[Tone::sweep(Pulse, 660.0, 1320.0, 0.05, 0.3)]),
    }
}

fn music() -> Vec<u8> {
    let mut tones = vec![
        Tone::note(Wave::Triangle, 110.0, 0.0, 4.0, 0.15),
        Tone::note(Wave::Triangle, 87.0, 4.0, 4.0, 0.15),
    ];
    for (i, hz) in [220.0, 262.0, 330.0, 262.0, 196.0, 233.0, 294.0, 233.0]
        .into_iter()
        .enumerate()
    {
        tones.push(Tone::note(Wave::Pulse, hz, i as f32, 0.42, 0.1));
    }
    waveform(8.0, &tones)
}

fn load(bytes: Vec<u8>) -> Option<Retained<NSSound>> {
    NSSound::initWithData(NSSound::alloc(), &NSData::with_bytes(&bytes))
}

#[derive(Default)]
pub struct Audio {
    effects: HashMap<Cue, Option<Retained<NSSound>>>,
    music: Option<Retained<NSSound>>,
    music_volume: f32,
    effect_volume: f32,
}

impl Audio {
    pub fn update(
        &mut self,
        cues: impl Iterator<Item = Cue>,
        muted: bool,
        volume: f32,
        music_gain: f32,
    ) {
        let volume = if muted { 0.0 } else { volume.clamp(0.0, 1.0) };
        if self.effect_volume != volume {
            for sound in self.effects.values().flatten() {
                if volume == 0.0 {
                    sound.stop();
                } else {
                    sound.setVolume(volume);
                }
            }
            self.effect_volume = volume;
        }
        let level = music_gain * volume;
        if self.music_volume != level {
            if level > 0.0 && self.music.is_none() {
                self.music = load(music());
            }
            if let Some(sound) = &self.music {
                if level == 0.0 {
                    sound.stop();
                } else {
                    sound.setVolume(level);
                    if !sound.isPlaying() {
                        sound.setLoops(true);
                        sound.play();
                    }
                }
            }
            self.music_volume = level;
        }
        // The iterator drains the session queue even when output is muted.
        for cue in cues {
            if volume == 0.0 {
                continue;
            }
            if let Some(sound) = self.effects.entry(cue).or_insert_with(|| load(effect(cue))) {
                if sound.isPlaying() {
                    sound.stop();
                }
                sound.setVolume(volume);
                sound.play();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_waves_have_non_silent_pcm_and_decode_in_appkit() {
        for cue in [
            Cue::Shoot,
            Cue::EnemyShoot,
            Cue::Hit,
            Cue::Explosion,
            Cue::Appear,
            Cue::Pickup,
            Cue::LifeLost,
            Cue::StageClear,
            Cue::GameOver,
            Cue::Complete,
            Cue::MenuMove,
            Cue::MenuSelect,
        ] {
            let wave = effect(cue);
            assert_eq!(&wave[..4], b"RIFF");
            assert_eq!(
                u32::from_le_bytes(wave[40..44].try_into().unwrap()) as usize,
                wave.len() - 44
            );
            assert!(wave[44..].iter().any(|v| *v != 0));
            assert!(load(wave).unwrap().duration() > 0.0);
        }
        let theme = music();
        assert_eq!(theme.len(), 44 + 8 * RATE as usize * 2);
        assert!((load(theme).unwrap().duration() - 8.0).abs() < 0.01);
    }
}
