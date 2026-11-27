# Architecture

Hoshiyomi is a Cargo workspace with a device-independent DSP crate and a Truce
plugin/standalone crate:

```text
crates/hoshiyomi-dsp/
  engine.rs       voice pool, note lifecycle, block rendering
  voice.rs        oscillator + ADSR + filter state for one note
  oscillator.rs   phase-continuous sine/triangle wavetable lookup
  envelope.rs     validated ADSR parameters and sample-counted stages
  filter.rs       stateful one-pole low-pass with block-smoothed cutoff
  midi.rs         equal-tempered MIDI pitch conversion

crates/hoshiyomi-plugin/
  lib.rs          Truce parameters, MIDI/audio processing, plugin metadata
  editor.rs       egui controls, mouse piano, and editor keyboard input
  main.rs         Truce standalone runner entry point
  truce.toml      vendor and instrument identity for plugin formats
```

## Audio flow

The host or Truce standalone runner supplies sample rate, audio buffers, host
parameters, and MIDI events to `Hoshiyomi::process`. The plugin adapter updates
the DSP engine's current controls, applies MIDI note events at their sample
offsets, renders each sample, and writes the mono synth mix to the selected mono
or stereo output bus. Rust owns the fixed eight-voice pool and per-voice state.

The standalone runner provides laptop QWERTY-to-MIDI input. The egui piano and
editor keyboard publish a note bitmask through atomics on the shared Truce
parameter object. The audio thread observes that mask at block boundaries; the
editor never mutates voices directly. DAW keyboard forwarding remains host- and
focus-dependent.

## Realtime and testing boundaries

`hoshiyomi-dsp` has no Truce, GUI, or device dependencies and allocates its voice
pool and waveform tables during construction. The process path is intended to
avoid heap allocation and locks. Plugin tests exercise MIDI rendering, state
metadata, and audio-thread allocation behavior without requiring a DAW or sound
device.

CLAP, VST3, and standalone are built by Truce from the plugin crate. Fedora
builds need a C/C++ toolchain, GUI development libraries, and ALSA/JACK
development packages for standalone audio. The development container targets
Alpine/musl, so rebuild bundles on Fedora before using them there.
