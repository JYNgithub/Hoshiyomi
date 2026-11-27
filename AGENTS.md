# Repository guidance

- The primary implementation is the Rust Cargo workspace. `crates/hoshiyomi-dsp`
  owns device- and plugin-independent DSP; `crates/hoshiyomi-plugin` adapts it
  to Truce VST3/CLAP/standalone and provides the egui editor.
- Keep the DSP crate independent of Truce, GUI code, and audio devices. The
  plugin's `process()` path must remain allocation-free and non-blocking; run
  the Truce audio allocation test when changing it.
- The standalone runner provides QWERTY-to-MIDI input. The egui piano and
  editor keyboard use a lock-free note mask; keyboard input inside a DAW editor
  depends on host focus and forwarding.
- From the repository root, run `cargo test -p hoshiyomi-dsp` and
  `cargo test -p hoshiyomi-plugin --no-default-features`. Full VST3/standalone
  builds need Truce's platform-native dependencies; see `README.md`.
- The Rust targets are Fedora/Linux first and Windows later; macOS is optional.
  Physical audio and host-loading checks must be done on a desktop host with an
  audio device and DAW. The development container has no desktop audio device
  or GPU, and currently lacks the C++ compiler and ALSA/pkg-config development
  dependencies needed for VST3 and standalone builds.
- The container targets `x86_64-alpine-linux-musl`; rebuild plugin bundles on
  Fedora before installing/loading them there.
- Check `README.md` and `docs/roadmap.md` for implementation and verification
  status; do not treat planned behavior or unsupported host builds as verified.
