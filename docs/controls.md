# Controls and keyboard mapping

Run the standalone synthesizer from `crates/hoshiyomi-plugin`:

```sh
cargo truce run
```

The editor provides waveform, output volume, low-pass cutoff, ADSR controls,
and a visible C4–C5 piano keyboard. The piano can be played with the mouse or
laptop keyboard.

## Synth controls

- **Waveform:** sine or triangle.
- **Output volume:** 0–100% linear level with parameter smoothing.
- **Attack, decay, release:** 0–30 seconds. **Sustain:** 0–1 linear level.
- **Low-pass cutoff:** logarithmic 20 Hz–20 kHz range, limited to Nyquist by the
  active sample rate.

Each voice is scaled by the eight-voice polyphony budget before mixing. The
current mono voice sum is duplicated to the plugin's mono/stereo output layouts.

## Piano and laptop keyboard

The editor keyboard mapping is chromatic from C4 through C5:

| Note | Key | Note | Key |
| --- | --- | --- | --- |
| C4 | `A` | C♯4 | `W` |
| D4 | `S` | D♯4 | `E` |
| E4 | `D` | — | — |
| F4 | `F` | F♯4 | `T` |
| G4 | `G` | G♯4 | `Y` |
| A4 | `H` | A♯4 | `U` |
| B4 | `J` | — | — |
| C5 | `K` | — | — |

The standalone runner has its own QWERTY-to-MIDI mapping. Embedded plugin-editor
keyboard input depends on whether the DAW gives the editor focus and forwards
key events; DAW MIDI input remains the normal host-playing path.
