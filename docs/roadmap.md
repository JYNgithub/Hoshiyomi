# Roadmap

## Implemented — Rust baseline

- **DSP crate:** implemented the current prototype's sine/triangle oscillator,
  MIDI pitch conversion, eight-voice allocator/stealer, linear ADSR, and
  one-pole low-pass filter. DSP code has no Truce, GUI, or audio-device
  dependency.
- **Plugin integration:** Truce instrument metadata, host MIDI handling,
  host parameters/state, release-to-silence behavior, and a release CLAP bundle
  are implemented. VST3 and standalone targets are configured.
- **Editor:** egui controls and a playable one-octave piano use a starfield
  backdrop, midnight-blue surfaces, icy-blue accents, rotary knobs, and a
  vertical volume fader. Plugin-editor keyboard input is focus-dependent; the
  Truce standalone runner also supplies its own QWERTY-to-MIDI mapping. The
  refreshed appearance still needs a Fedora desktop review.
- **Automated checks:** 17 DSP tests and 7 plugin tests pass, including MIDI
  audio rendering, state/editor metadata, keyboard/piano mapping, and an
  audio-thread allocation check.

## Verification status

- `cargo test -p hoshiyomi-dsp` passes.
- `cargo test -p hoshiyomi-plugin --no-default-features` passes.
- `cargo truce build --clap` builds a release `Hoshiyomi.clap` bundle in the
  development container as a compile check. The container target is
  `x86_64-alpine-linux-musl`; rebuild on Fedora before installing/loading it
  there.
- The container's Truce doctor reports no C++ compiler, blocking its VST3 shim.
  The standalone build also needs `pkg-config` and ALSA development files,
  which are absent here. The container has no desktop audio device or GPU, so
  standalone playback and headless egui screenshots were unavailable.
- On Fedora, `cargo truce doctor` passes its required compiler/config checks,
  and `cargo truce install --vst3 --debug` successfully installed
  `~/.vst3/Hoshiyomi.vst3`. It has not been loaded in a DAW. Standalone audio
  and laptop-keyboard playback still need a host check. Windows support is a
  required follow-up; macOS remains optional.

## Next milestones

1. **Fedora standalone verification:** run the standalone; verify audio, laptop
   keyboard, mouse piano, controls, and note release. Load the already-built
   VST3 in a DAW later when one is available; test MIDI, state restore, and
   release tails.
2. **Windows verification:** build standalone and VST3 on Windows, test audio
   and keyboard input, load the plugin in a DAW, and verify packaging.
3. **Expand the synth:** add the second oscillator, gain staging/detuning, then
   LFO/filter modulation. Design pitch-appropriate band-limited tables before
   adding saw or square waveforms.
4. **Optional macOS target:** validate standalone/VST3 and consider Audio Unit
   packaging if macOS becomes a required release platform.

## Known limitations and technical notes

- The triangle wavetable is not band-limited and can alias at higher notes.
- The current voice engine renders a mono sum, copied to each output channel.
- Keyboard input inside plugin editors depends on DAW focus and key forwarding;
  the standalone runner owns its window and receives QWERTY input directly.
- Rust real-time safety still depends on keeping future processing changes
  allocation- and lock-free. The plugin's in-process allocation test guards the
  current process path.
