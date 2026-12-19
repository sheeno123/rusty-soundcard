//! Virtual USB audio devices served over USB/IP on the loopback interface, which the signed usbip-win2 driver attaches:
//! Windows' own USB audio driver then shows them as ordinary sound devices.
//!
//! From usbip-audio 0.1.0 (https://github.com/network-audio/usbip-audio, MIT, see LICENSE). Changes for Rusty: without
//! the UAC1 speaker and the usbip.exe helper; recording devices are line inputs; the audio threads run at high priority.

mod clock;
mod device;
mod server;
pub mod uac2;

pub use clock::{Clock, MonotonicClock};
pub use device::{IsoEndpoint, IsoTiming, Notifier, Setup, Speed, UsbDevice, EPIPE};
pub use server::Server;