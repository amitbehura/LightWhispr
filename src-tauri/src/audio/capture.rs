use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex,
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use super::resample::{resample, to_mono};

const TARGET_SAMPLE_RATE: u32 = 16_000;

pub struct CaptureHandle {
    stop_flag: Arc<AtomicBool>,
    result_rx: mpsc::Receiver<Vec<f32>>,
    thread: Option<JoinHandle<()>>,
}

impl CaptureHandle {
    pub fn stop(mut self) -> Vec<f32> {
        self.stop_flag.store(true, Ordering::SeqCst);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.result_rx.recv().unwrap_or_default()
    }
}

pub fn start_capture() -> Result<CaptureHandle, String> {
    let stop_flag = Arc::new(AtomicBool::new(false));
    let (result_tx, result_rx) = mpsc::channel();
    let thread_stop_flag = stop_flag.clone();

    let thread = thread::spawn(move || {
        if let Err(e) = run_capture(&thread_stop_flag, &result_tx) {
            eprintln!("audio capture error: {e}");
            let _ = result_tx.send(Vec::new());
        }
    });

    Ok(CaptureHandle {
        stop_flag,
        result_rx,
        thread: Some(thread),
    })
}

fn run_capture(
    stop_flag: &Arc<AtomicBool>,
    result_tx: &mpsc::Sender<Vec<f32>>,
) -> Result<(), String> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or("no default input device found")?;
    let config = device
        .default_input_config()
        .map_err(|e| e.to_string())?;

    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let samples: Arc<Mutex<Vec<f32>>> = Arc::new(Mutex::new(Vec::new()));
    let samples_cb = samples.clone();

    let err_fn = |err| eprintln!("audio stream error: {err}");

    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                if let Ok(mut buf) = samples_cb.lock() {
                    buf.extend_from_slice(data);
                }
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config.into(),
            move |data: &[i16], _: &cpal::InputCallbackInfo| {
                if let Ok(mut buf) = samples_cb.lock() {
                    buf.extend(data.iter().map(|s| *s as f32 / i16::MAX as f32));
                }
            },
            err_fn,
            None,
        ),
        other => return Err(format!("unsupported sample format: {other:?}")),
    }
    .map_err(|e| e.to_string())?;

    stream.play().map_err(|e| e.to_string())?;

    while !stop_flag.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(20));
    }

    drop(stream);

    let raw = samples.lock().map(|g| g.clone()).unwrap_or_default();
    let mono = to_mono(&raw, channels);
    let resampled = resample(&mono, sample_rate, TARGET_SAMPLE_RATE);
    result_tx.send(resampled).map_err(|e| e.to_string())?;

    Ok(())
}
