use super::note::Note;

// ── Types ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum TriadType {
    Major,
    Minor,
    Diminished,
    Augmented,
}

/// Le rôle d'une note dans la triade
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
pub enum Role {
    Root,
    Third,
    Fifth,
}

/// Une note avec son rôle dans la triade
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct NoteWithRole {
    pub note: Note,
    pub role: Role,
}

// ── Parsing ──────────────────────────────────────────────────────────────────

impl TriadType {
    /// Parse une &str en TriadType
    pub fn from_str(s: &str) -> Result<TriadType, String> {
        match s.to_lowercase().as_str() {
            "major" | "maj" => Ok(TriadType::Major),
            "minor" | "min" => Ok(TriadType::Minor),
            "diminished" | "dim" => Ok(TriadType::Diminished),
            "augmented" | "aug" => Ok(TriadType::Augmented),
            _ => Err(format!(
                "Type de triade inconnu : '{}'. Valeurs acceptées : major, minor, diminished, augmented",
                s
            )),
        }
    }
}

// ── Logique musicale ─────────────────────────────────────────────────────────

/// Construit une triade à partir d'une fondamentale et d'un type.
/// Retourne les 3 notes avec leur rôle (root / third / fifth).
///
/// Intervalles en demi-tons :
///   Major      : 0 – 4 – 7
///   Minor      : 0 – 3 – 7
///   Diminished : 0 – 3 – 6
///   Augmented  : 0 – 4 – 8
pub fn build_triad(root: Note, triad_type: TriadType) -> [NoteWithRole; 3] {
    let (third_interval, fifth_interval) = match triad_type {
        TriadType::Major => (4, 7),
        TriadType::Minor => (3, 7),
        TriadType::Diminished => (3, 6),
        TriadType::Augmented => (4, 8),
    };

    [
        NoteWithRole {
            note: root,
            role: Role::Root,
        },
        NoteWithRole {
            note: root.transpose(third_interval),
            role: Role::Third,
        },
        NoteWithRole {
            note: root.transpose(fifth_interval),
            role: Role::Fifth,
        },
    ]
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c_major_est_c_e_g() {
        let triad = build_triad(Note::C, TriadType::Major);
        assert_eq!(triad[0].note, Note::C);
        assert_eq!(triad[1].note, Note::E);
        assert_eq!(triad[2].note, Note::G);
    }

    #[test]
    fn a_minor_est_a_c_e() {
        let triad = build_triad(Note::A, TriadType::Minor);
        assert_eq!(triad[0].note, Note::A);
        assert_eq!(triad[1].note, Note::C);
        assert_eq!(triad[2].note, Note::E);
    }

    #[test]
    fn role_sont_corrects() {
        let triad = build_triad(Note::G, TriadType::Major);
        assert_eq!(triad[0].role, Role::Root);
        assert_eq!(triad[1].role, Role::Third);
        assert_eq!(triad[2].role, Role::Fifth);
    }

    #[test]
    fn parsing_insensible_a_la_casse() {
        assert!(TriadType::from_str("Major").is_ok());
        assert!(TriadType::from_str("MINOR").is_ok());
        assert!(TriadType::from_str("jazz").is_err());
    }
}
