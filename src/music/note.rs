#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Note {
    C,
    Cs,
    D,
    Ds,
    E,
    F,
    Fs,
    G,
    Gs,
    A,
    As,
    B,
}

impl Note {
    /// Convertit un index 0–11 en Note.
    pub fn from_index(i: u8) -> Note {
        match i {
            0 => Note::C,
            1 => Note::Cs,
            2 => Note::D,
            3 => Note::Ds,
            4 => Note::E,
            5 => Note::F,
            6 => Note::Fs,
            7 => Note::G,
            8 => Note::Gs,
            9 => Note::A,
            10 => Note::As,
            11 => Note::B,
            _ => unreachable!(),
        }
    }

    /// Transpose une note de N demi-tons.
    /// Le % 12 assure qu'on reste dans l'octave (chromatique circulaire).
    /// Exemple : Note::A.transpose(3) → Note::C
    pub fn transpose(self, semitones: u8) -> Note {
        let index = self as u8;
        Note::from_index((index + semitones) % 12)
    }

    pub fn from_str(s: &str) -> Result<Note, String> {
        match s {
            "C" => Ok(Note::C),
            "C#" | "Cs" | "Db" => Ok(Note::Cs),
            "D" => Ok(Note::D),
            "D#" | "Ds" | "Eb" => Ok(Note::Ds),
            "E" => Ok(Note::E),
            "F" => Ok(Note::F),
            "F#" | "Fs" | "Gb" => Ok(Note::Fs),
            "G" => Ok(Note::G),
            "G#" | "Gs" | "Ab" => Ok(Note::Gs),
            "A" => Ok(Note::A),
            "A#" | "As" | "Bb" => Ok(Note::As),
            "B" => Ok(Note::B),
            _ => Err(format!(
                "Note inconnue : '{}'. Valuers acceptées : C, C#, D, D#, E, F, F#, G, G#, A, A#, B",
                s
            )),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Note::C => "C",
            Note::Cs => "C#",
            Note::D => "D",
            Note::Ds => "D#",
            Note::E => "E",
            Note::F => "F",
            Note::Fs => "F#",
            Note::G => "G",
            Note::Gs => "G#",
            Note::A => "A",
            Note::As => "A#",
            Note::B => "B",
        }
    }
}

// ── Tests unitaires ────────────────────────────────────────────────────────
// cargo test -- --nocapture pour voir les prints
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose_reste_dans_loctave() {
        // B + 1 demi-ton = C (pas de "B#" qui déborderait)
        assert_eq!(Note::B.transpose(1), Note::C);
    }

    #[test]
    fn transpose_tierce_majeure() {
        // C + 4 demi-tons = E (tierce majeure)
        assert_eq!(Note::C.transpose(4), Note::E);
    }

    #[test]
    fn from_str_accepte_bemols() {
        // Bb et A# sont la même note
        assert_eq!(Note::from_str("Bb"), Note::from_str("A#"));
    }

    #[test]
    fn from_str_rejette_note_invalide() {
        assert!(Note::from_str("H").is_err());
    }
}
