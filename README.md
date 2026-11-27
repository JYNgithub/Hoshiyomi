# Hoshiyomi

Hoshiyomi is a synthesizer for rich, evolving pads and expressive textures. The
Rust implementation is being built as both a local standalone instrument and a
VST3/CLAP plugin, with one shared DSP engine and an egui editor. It does not
require a DAW to play in standalone mode.

## Rust implementation status

- **DSP crate:** phase-continuous sine and triangle wavetable oscillators,
  eight-voice allocation and stealing, MIDI pitch conversion, linear ADSR,
  smoothed one-pole low-pass filter, and mono-to-stereo output support.
- **Plugin/editor:** Truce integration with host MIDI, automatable parameters,
  state handling, and a starfield-themed egui editor with rotary knobs, a
  vertical volume fader, waveform selector tiles, and playable piano.
- **Standalone input:** Truce's standalone runner provides QWERTY-to-MIDI input;
  the editor also provides computer-key and mouse piano input.
- **Build verification:** all 17 DSP tests and 7 plugin tests pass. A release
  CLAP bundle compiles in the Alpine/musl development container; rebuild it on
  Fedora before use. On Fedora, Truce built the debug VST3 and the install was
  verified; it has since been uninstalled. It has not been loaded in a DAW, and
  standalone playback has not yet been host-verified.
- **Platform target:** Fedora/Linux first, Windows required later, macOS
  optional. Fedora VST3 compilation/installation is verified; host loading and
  standalone audio are pending, and Windows/macOS remain unverified.

## Rust setup

Install Rust 1.92 or newer and Truce's native build dependencies. On Fedora,
the core packages are:

```sh
sudo dnf5 group install "Development Tools"
sudo dnf5 install pkgconf-pkg-config alsa-lib-devel jack-audio-connection-kit-devel
cargo install cargo-truce
```

Truce's egui editor also needs its Linux GUI development libraries; see the
[Truce install guide](https://truce.audio/docs/guide/install/) for current
Fedora/system package details. Then check the environment:

```sh
cargo truce doctor
```

## Run and build

From the plugin crate directory:

```sh
cd crates/hoshiyomi-plugin
cargo truce run
```

The standalone runner launches the editor and audio output. Its QWERTY piano
uses `A S D F G H J K` for the white keys and `W E T Y U` for the black keys in
the first octave. You can also play with the mouse piano. The standalone runner
supports device selection and sample-rate/buffer-size options; use
`cargo truce run -- --help` to see them.

Build distributable plugin bundles without installing them:

```sh
cargo truce build --clap --vst3
```

Install them into the per-user plugin directories:

```sh
cargo truce install --clap --vst3
```

Truce also supports Windows standalone and VST3 builds from this Rust project.
Windows builds, host loading, and packaging have not yet been verified.

## Tests

From the repository root:

```sh
cargo test -p hoshiyomi-dsp
cargo test -p hoshiyomi-plugin --no-default-features
```

The DSP crate has no audio-device dependency. The plugin tests use Truce's
in-process MIDI/audio driver, including a check that processing makes no audio
thread allocations. Full workspace/format builds require the native
dependencies listed above.

## Repository map

```text
ProjectHoshiyomi/
├── Cargo.toml                         Cargo workspace and shared Rust settings
├── Cargo.lock                         Locked dependency versions
├── README.md                          Setup, usage, status, and this map
├── AGENTS.md                          Repository-specific coding guidance
├── .gitignore                         Ignores generated Rust build output
├── crates/
│   ├── hoshiyomi-dsp/
│   │   ├── Cargo.toml                 Independent DSP crate manifest
│   │   └── src/
│   │       ├── lib.rs                 Public DSP API
│   │       ├── engine.rs              Voice pool, MIDI notes, mixing/rendering
│   │       ├── voice.rs               One voice's oscillator/envelope/filter
│   │       ├── oscillator.rs          Sine/triangle wavetables and phase
│   │       ├── envelope.rs            ADSR stages
│   │       ├── filter.rs              One-pole low-pass filter
│   │       └── midi.rs                MIDI note to frequency conversion
│   └── hoshiyomi-plugin/
│       ├── Cargo.toml                 Truce, egui, format features
│       ├── truce.toml                  Vendor and instrument/plugin identity
│       ├── .gitignore                  Local build/signing config exclusions
│       ├── .cargo/config.toml          Local signing/build settings (placeholders)
│       └── src/
│           ├── lib.rs                  Truce params, MIDI/audio adapter, exports
│           ├── editor.rs               egui controls and playable piano
│           └── main.rs                 Standalone runner entry point
├── docs/
│   ├── architecture.md                 DSP/plugin/UI boundaries and audio flow
│   ├── controls.md                     Parameters and keyboard mapping
│   ├── dsp-fundamentals.md             DSP concepts and current implementation
│   └── roadmap.md                      Progress and verification status
└── target/                             Generated build output; Git-ignored
```

`hoshiyomi-dsp` is plain Rust and does not depend on Truce, egui, or audio
devices. `hoshiyomi-plugin` contains the Truce VST3/CLAP/standalone adapter and
the **Rust + egui** frontend. The editor has a starfield backdrop, midnight-blue
surfaces, icy-blue accents, waveform selector tiles, rotary knobs, a vertical
volume fader, and a playable piano. The VST3-specific bridge is supplied by
Truce; the synth and frontend are not C++.

The audio processor owns the voice and filter state. Host MIDI events and
lock-free editor note state reach that processor at block/sample boundaries;
the GUI never mutates DSP state directly.

## Current limitations

- The triangle wavetable is not band-limited and can alias at high pitches.
- The second oscillator, detuning, LFO, and modulation are not implemented yet.
- The current mono voice mix is duplicated to stereo plugin outputs; stereo
  voice processing is not implemented.
- Fedora/Linux is the first verification target. Windows and macOS still need
  host testing.

See [`docs/roadmap.md`](docs/roadmap.md) for sequencing and verification notes.
