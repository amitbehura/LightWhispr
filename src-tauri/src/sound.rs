use once_cell::sync::Lazy;

const SAMPLE_RATE: u32 = 44100;
const DURATION_MS: u32 = 120;
const AMPLITUDE: f32 = 0.25;

static START_WAV: Lazy<Vec<u8>> = Lazy::new(|| generate_wav(440.0, 520.0));
static STOP_WAV: Lazy<Vec<u8>> = Lazy::new(|| generate_wav(480.0, 360.0));

fn generate_wav(freq_start: f32, freq_end: f32) -> Vec<u8> {
    let num_samples = (SAMPLE_RATE * DURATION_MS / 1000) as usize;
    let data_size = num_samples * 2;
    let file_size = 36 + data_size;

    let mut wav = Vec::with_capacity(file_size + 8);

    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(file_size as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // byte rate
    wav.extend_from_slice(&2u16.to_le_bytes()); // block align
    wav.extend_from_slice(&16u16.to_le_bytes()); // bits per sample

    // data chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(data_size as u32).to_le_bytes());

    for i in 0..num_samples {
        let t = i as f32 / num_samples as f32;
        let freq = freq_start + (freq_end - freq_start) * t;
        let phase = 2.0 * std::f32::consts::PI * freq * (i as f32 / SAMPLE_RATE as f32);
        let sine = phase.sin();

        // smooth fade-in/out envelope
        let fade_samples = num_samples / 5;
        let envelope = if i < fade_samples {
            i as f32 / fade_samples as f32
        } else if i > num_samples - fade_samples {
            (num_samples - i) as f32 / fade_samples as f32
        } else {
            1.0
        };

        let sample = (sine * AMPLITUDE * envelope * 32767.0) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }

    wav
}

#[cfg(windows)]
pub fn play_start() {
    play_wav(&START_WAV);
}

#[cfg(windows)]
pub fn play_stop() {
    play_wav(&STOP_WAV);
}

#[cfg(windows)]
fn play_wav(data: &[u8]) {
    use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY};
    use windows::core::PCWSTR;

    unsafe {
        let _ = PlaySoundW(
            PCWSTR(data.as_ptr() as *const u16),
            None,
            SND_MEMORY | SND_ASYNC,
        );
    }
}

#[cfg(not(windows))]
pub fn play_start() {}

#[cfg(not(windows))]
pub fn play_stop() {}
