use super::note::Note;
use super::triad::{NoteWithRole, Role};

// ── Types ────────────────────────────────────────────────────────────────────

/// Une position physique sur le manche
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub struct Position {
    pub string: u8,
    pub fret: u8,
    pub note: Note,
    pub role: Role,
}

/// Accordage standard basse 4 cordes
const TUNING: [Note; 4] = [Note::E, Note::A, Note::D, Note::G];

/// Nombre de cases modélisées
const FRETS: u8 = 24;

// ── Génération du manche ─────────────────────────────────────────────────────

/// Génère toutes les positions du manche : 4 cordes x 25 cases = 100 positions
/// Chaque position conteint la note correspondante caluclée par transposition
pub fn generate_fretboard() -> Vec<Note> {
    let mut positions = Vec::with_capacity(4 * (FRETS as usize + 1));

    for open_note in TUNING.iter() {
        for fret in 0..=FRETS {
            positions.push(open_note.transpose(fret));
        }
    }

    positions
}

// ── Recherche des positions de triade ────────────────────────────────────────

/// Trouve toutes les positions sur le manche où jouer les notes de la triade
/// Assoicie chaque position à son rôle (root / third / fifth)
pub fn find_triad_positions(triad: &[NoteWithRole; 3]) -> Vec<Position> {
    let mut result = Vec::new();

    for (string_idx, open_note) in TUNING.iter().enumerate() {
        for fret in 0..=FRETS {
            let note_at_fret = open_note.transpose(fret);

            if let Some(nwr) = triad.iter().find(|nwr| nwr.note == note_at_fret) {
                result.push(Position {
                    string: string_idx as u8,
                    fret,
                    note: nwr.note,
                    role: nwr.role,
                });
            }
        }
    }

    result
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::super::triad::{TriadType, build_triad};
    use super::*;

    #[test]
    fn fretboard_a_100_positions() {
        assert_eq!(generate_fretboard().len(), 100);
    }

    #[test]
    fn corde_a_vide_e_est_note_e() {
        let fb = generate_fretboard();
        assert_eq!(fb[0], Note::E);
    }

    #[test]
    fn c_major_a_des_positions_sur_chaque_corde() {
        let triad = build_triad(Note::C, TriadType::Major);
        let positions = find_triad_positions(&triad);

        // Vérifie qu'on a au moins une position par corde
        for string in 0..4 {
            assert!(
                positions.iter().any(|p| p.string == string),
                "Aucune position sur la corde {}",
                string
            );
        }
    }

    #[test]
    fn toutes_les_positions_ont_le_bon_role() {
        let triad = build_triad(Note::G, TriadType::Minor);
        let positions = find_triad_positions(&triad);

        for pos in &positions {
            let expected_role = triad
                .iter()
                .find(|nwr| nwr.note == pos.note)
                .map(|nwr| nwr.role);
            assert_eq!(Some(pos.role), expected_role);
        }
    }
}
