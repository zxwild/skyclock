#[cfg(not(target_arch = "wasm32"))]
#[path = "backend_cpal.rs"]
mod platform;

#[cfg(target_arch = "wasm32")]
#[path = "backend_web.rs"]
mod platform;

pub use platform::AudioOutputBackend;
