//! The two kinds of card Rusty makes: one that programs play into, and one that they record from.
//! Here, what is played into the first comes out of the second.
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use usbip_audio::uac2::{Uac2Config, Uac2Device, Uac2Streams};
use usbip_audio::{MonotonicClock, Server};

/// Sound on its way from one card to the other.
struct Pipe(Arc<Mutex<VecDeque<i32>>>);
impl Uac2Streams for Pipe {
    fn playback(&self, _: u64, samples: &[i32]) {
        let mut q = self.0.lock().unwrap();
        q.extend(samples);
        let old = q.len().saturating_sub(9600); // at most 100 ms: nobody may be recording
        q.drain(..old);
    }
    fn capture(&self, _: u64, samples: &mut [i32]) {
        let mut q = self.0.lock().unwrap();
        samples.fill_with(|| q.pop_front().unwrap_or(0));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sound = Arc::new(Mutex::new(VecDeque::new()));
    let server = Server::start(0, Arc::new(MonotonicClock::new()))?;
    for (bus, serial, outputs, inputs) in [("1-1", "EXAMPLE-PLAY", 2, 0), ("1-2", "EXAMPLE-RECORD", 0, 2)] {
        let card = Uac2Device::new(
            Uac2Config {
                vendor_id: 0x1209,
                product_id: 0x0001, // the pid.codes test ID, see the README
                bcd_device: 0x0100,
                manufacturer: "Rusty".into(),
                product: "Rusty".into(),
                serial: serial.into(),
                sample_rate: 48000,
                playback_channels: outputs,
                capture_channels: inputs,
                playback_name: None,
                capture_name: None,
                capture_connector: false,
            },
            Pipe(sound.clone()),
        )?;
        server.add(bus, Arc::new(card));
        println!("usbip --tcp-port {} attach --remote 127.0.0.1 --bus-id {bus} --once --receive-mode low-latency", server.port());
    }
    println!("Press Enter to stop.");
    std::io::stdin().read_line(&mut String::new())?;
    Ok(())
}
