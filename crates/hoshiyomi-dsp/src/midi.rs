/// Convert a MIDI note number into equal-tempered frequency in hertz.
pub fn midi_note_to_frequency(note: u8) -> f64 {
    440.0 * 2.0_f64.powf((f64::from(note) - 69.0) / 12.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_notes_match_equal_temperament() {
        assert!((midi_note_to_frequency(69) - 440.0).abs() < 1e-10);
        assert!((midi_note_to_frequency(60) - 261.625_565_300_598_6).abs() < 1e-9);
        assert!((midi_note_to_frequency(57) - 220.0).abs() < 1e-10);
    }
}
