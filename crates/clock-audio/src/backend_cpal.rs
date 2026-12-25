use bevy::prelude::info;
use clock_core::AudioConfig;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, Stream};
use crossbeam_channel::{Receiver, Sender, bounded};

use crate::engine::{AudioCommand, AudioSynthEngine};

/// Live cross-platform real-time audio backend powered by `cpal` (ALSA/PipeWire, WASAPI, CoreAudio).
///
/// If no audio hardware is available (e.g. headless CI or containerized VM), initializes cleanly
/// in silent fallback mode without panicking while preserving the full command channel API.
pub struct AudioOutputBackend {
    tx: Sender<AudioCommand>,
    /// Kept alive for the lifetime of the app so the OS audio callback keeps streaming.
    _stream: Option<Stream>,
    pub has_audio_device: bool,
}

// SAFETY: `cpal::Stream` is kept on the main resource solely to preserve stream lifetime and is
// never mutated across threads; all communication occurs through the thread-safe `Sender`.
unsafe impl Send for AudioOutputBackend {}
unsafe impl Sync for AudioOutputBackend {}

impl AudioOutputBackend {
    /// Starts the real-time audio stream if an output device is present; otherwise runs silently.
    pub fn start(volumes: AudioConfig) -> Self {
        let (tx, rx) = bounded::<AudioCommand>(256);

        match try_start_cpal_stream(volumes, rx) {
            Ok(stream) => {
                info!("Procedural real-time audio synthesizer started");
                Self {
                    tx,
                    _stream: Some(stream),
                    has_audio_device: true,
                }
            }
            Err(reason) => {
                info!("Procedural audio running in silent headless fallback ({reason})");
                Self {
                    tx,
                    _stream: None,
                    has_audio_device: false,
                }
            }
        }
    }

    /// Creates a silent backend explicitly for automated headless tests.
    pub fn headless_silent() -> (Self, Receiver<AudioCommand>) {
        let (tx, rx) = bounded::<AudioCommand>(256);
        (
            Self {
                tx,
                _stream: None,
                has_audio_device: false,
            },
            rx,
        )
    }

    /// Non-blocking enqueue of an [`AudioCommand`] to the real-time audio thread.
    pub fn send(&self, cmd: AudioCommand) {
        let _ = self.tx.try_send(cmd);
    }

    /// No-op on native platforms where `cpal` pulls frames from its dedicated OS audio thread.
    pub fn pump(&self) {}
}

fn try_start_cpal_stream(
    volumes: AudioConfig,
    rx: Receiver<AudioCommand>,
) -> Result<Stream, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no default audio output device".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("default output config unavailable: {e}"))?;

    let sample_format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let sample_rate = config.sample_rate as f32;
    let channels = config.channels as usize;

    let engine = AudioSynthEngine::new(sample_rate, volumes);

    let stream = match sample_format {
        SampleFormat::F32 => build_typed_stream::<f32>(&device, &config, channels, engine, rx)?,
        SampleFormat::I16 => build_typed_stream::<i16>(&device, &config, channels, engine, rx)?,
        SampleFormat::U16 => build_typed_stream::<u16>(&device, &config, channels, engine, rx)?,
        other => return Err(format!("unsupported sample format: {other:?}")),
    };

    stream
        .play()
        .map_err(|e| format!("failed to start audio stream: {e}"))?;
    Ok(stream)
}

fn build_typed_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    channels: usize,
    mut engine: AudioSynthEngine,
    rx: Receiver<AudioCommand>,
) -> Result<Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let ch = channels.max(1);
    device
        .build_output_stream(
            config,
            move |data: &mut [T], _| {
                while let Ok(cmd) = rx.try_recv() {
                    engine.apply_command(cmd);
                }
                for frame in data.chunks_mut(ch) {
                    let (l, r) = engine.render_stereo_frame();
                    if ch == 1 {
                        frame[0] = T::from_sample((l + r) * 0.5);
                    } else {
                        frame[0] = T::from_sample(l);
                        frame[1] = T::from_sample(r);
                        for extra in frame.iter_mut().skip(2) {
                            *extra = T::from_sample(0.0);
                        }
                    }
                }
            },
            |err| {
                bevy::prelude::warn!("Audio output stream error: {err}");
            },
            None,
        )
        .map_err(|e| format!("failed to build audio stream: {e}"))
}
