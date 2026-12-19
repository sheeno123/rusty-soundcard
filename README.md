# Rusty sound card

The virtual USB sound cards of [Rusty](https://lupitaudio.pages.dev/rusty/), a free mixer for Windows.

Each audio track in Rusty is a USB sound card that other programs play into, and each return is one they record from. The cards exist only in software. This is their complete source: the USB descriptors and control requests, the audio streams, and the USB/IP server that connects them.

- USB Audio Class 2.0, high speed, 24-bit, so Windows' own USB audio driver runs it
- A card has outputs, inputs or both; each card has its own serial number
- Connects over USB/IP on the same PC, through the [usbip-win2](https://github.com/vadimgrn/usbip-win2) driver

The Rusty app itself is not part of this repository. It supplies the sound through the `Uac2Streams` trait and gives each card its name.

## Try it

You need Windows, [Rust](https://rustup.rs) and the usbip-win2 driver.

    cargo run --example cards

It makes one playback card and one recording card, and prints the two commands that plug them in. What you play into the first can be recorded from the second.

## USB ID

Vendor `1209`, product `5275`, requested from [pid.codes](https://pid.codes). Until it is assigned, the example uses `1209:0001`, the pid.codes test ID. That one is for private testing only and must not be used in anything you give to others.

If you make your own device from this code, get your own ID.

## Credits and license

MIT, see [LICENSE](LICENSE). Based on [usbip-audio](https://github.com/network-audio/usbip-audio) 0.1.0 by Stephen von Takach. Changes: the UAC1 speaker and the usbip.exe helper are left out, recording devices are line inputs, and the audio threads run at high priority.
