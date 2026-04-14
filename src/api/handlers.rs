use axum::{extract::Query, response::Json};
use serde::{Deserialize, Serialize};

use crate::errors::AppError;
use crate::music::fretboard::find_triad_positions;
use crate::music::note::Note;
use crate::music::triad::{Role, TriadType, build_triad};

#[derive(Debug, Deserialize)]
pub struct TriadQuery {
    root: String,
    #[serde(rename = "type")]
    triad_type: String,
}

#[derive(Debug, Serialize)]
pub struct PositionDto {
    pub string: u8,
    pub fret: u8,
    pub note: String,
    pub role: String,
}

#[derive(Debug, Serialize)]
pub struct TriadResponse {
    pub root: String,
    pub triad_type: String,
    pub notes: Vec<String>,
    pub positions: Vec<PositionDto>,
}

pub async fn get_triad_positions(
    Query(params): Query<TriadQuery>,
) -> Result<Json<TriadResponse>, AppError> {
    let root = Note::from_str(&params.root).map_err(|e| AppError::bad_request(e))?;

    let triad_type =
        TriadType::from_str(&params.triad_type).map_err(|e| AppError::bad_request(e))?;

    let triad = build_triad(root, triad_type);

    let notes: Vec<String> = triad
        .iter()
        .map(|nwr| nwr.note.name().to_string())
        .collect();

    let positions = find_triad_positions(&triad);

    let positions_dto: Vec<PositionDto> = positions
        .into_iter()
        .map(|pos| PositionDto {
            string: pos.string,
            fret: pos.fret,
            note: pos.note.name().to_string(),
            role: match pos.role {
                Role::Root => "root".to_string(),
                Role::Third => "third".to_string(),
                Role::Fifth => "fifth".to_string(),
            },
        })
        .collect();

    Ok(Json(TriadResponse {
        root: root.name().to_string(),
        triad_type: match triad_type {
            TriadType::Major => "major".to_string(),
            TriadType::Minor => "minor".to_string(),
            TriadType::Diminished => "diminished".to_string(),
            TriadType::Augmented => "augmented".to_string(),
        },
        notes,
        positions: positions_dto,
    }))
}
