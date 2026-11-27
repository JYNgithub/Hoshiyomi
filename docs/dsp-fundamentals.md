# DSP fundamentals

This document explains the DSP components currently implemented and concepts
that will guide future extensions.

## Sample rate and buffers

The sample rate is the number of audio samples produced each second. In plugin
mode, the DAW chooses the sample rate and block size; the DSP engine is reset to
match. In standalone mode, Truce opens the selected audio device and supplies
its processing configuration. For example, 256 frames at 48 kHz represent about
5.33 ms of audio. Smaller blocks can lower interaction latency but leave less
time for each callback to finish.

## Oscillators, frequency, and phase

Frequency is measured in hertz (cycles per second). The oscillator stores phase
as a fraction of a cycle from 0 inclusive to 1 exclusive. Each sample advances
phase by `frequency / sample_rate`; wrapping phase back into that range allows a
small value to represent an indefinitely running oscillator. Keeping the phase
between calls avoids restarting each audio block at the start of a cycle.

The current sine and triangle shapes are stored in a periodic wavetable. A
sample's fractional table position is calculated from phase, and linear
interpolation blends the two neighboring entries. This reduces lookup
stair-steps compared with selecting only the nearest table entry.

## Aliasing and band-limited waveforms

Sampling can only represent frequencies below half the sample rate (the Nyquist
frequency). Harmonics above that limit fold back into lower frequencies and are
heard as aliasing. Sine has no harmonics above its fundamental. The current
piecewise-linear triangle has slope corners that contribute higher harmonics;
its wavetable is not pitch-mipmapped, so high notes can alias. Later saw and
square waveforms should use pitch-appropriate mipmapped tables or another
band-limited method rather than a naive discontinuity.

## MIDI notes and voices

MIDI note numbers are integers from 0 to 127. Equal temperament divides each
octave into twelve equal frequency ratios, so a semitone is a multiplication by
`2 ** (1/12)`. MIDI note 69 is defined as 440 Hz; the engine converts note
numbers to frequency with `440 * 2 ** ((note - 69) / 12)`.

A voice contains its own oscillator phase, envelope, and filter state. The
engine currently allocates up to eight voices, retriggers a repeated pitch
instead of creating a duplicate, and reuses a releasing voice before stealing
the oldest held voice if the pool is full. The mono mix divides each voice by
the configured voice budget to bound the sum without a limiter.

## Subtractive synthesis and the low-pass filter

Subtractive synthesis starts with a harmonically rich oscillator and removes
parts of its spectrum with a filter. The current one-pole low-pass filter keeps
state between blocks and uses the recurrence `y[n] = y[n-1] + alpha * (x[n] -
y[n-1])`. Its coefficient is `alpha = 1 - exp(-2*pi*cutoff/sample_rate)`.
For cutoff values between zero and Nyquist, alpha lies between zero and one, so
the update is stable and has no resonance. It attenuates high frequencies at
about 6 dB per octave. Cutoff changes ramp the coefficient across a block.

## ADSR envelopes

An amplitude envelope shapes a note over time: attack rises from silence, decay
moves to the sustain level, sustain holds while a key remains down, and release
fades after note-off. Applying an envelope allows notes to end smoothly instead
of abruptly stopping a waveform. Hoshiyomi uses linear segments measured in
sample counts; zero-duration stages are skipped immediately. If note-off arrives
during attack or decay, release starts from the current envelope level.
Retriggering during release starts a new attack from that current level.

## LFO modulation (planned)

A low-frequency oscillator (LFO) runs slowly and changes another parameter,
such as filter cutoff, over time. A bounded, gentle cutoff movement can make a
pad evolve without changing its overall loudness. No LFO is implemented yet.

## Audio callback constraints

The Truce `process()` path runs on the audio thread. It must avoid I/O, GUI work,
blocking locks, and heap allocation. Voice storage and wavetable data are
created before processing; host parameters use Truce's atomic parameter model,
and editor note state uses an atomic bitmask. An in-process Truce test checks
that MIDI-driven processing does not allocate on the audio thread. Future DSP
changes should keep this property and extend the test when adding new state.
