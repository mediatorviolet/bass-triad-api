# Bass Triad API

API REST pour les triades de basse.

## Utilisation

```bash
cargo run
```

Serveur: http://127.0.0.1:3000

## Endpoint

```
GET /api/triad?root=C&type=major
```

### Paramètres

- `root`: Note fondamentale (A-G, avec # ou b)
- `type`: Type de triade (`major`, `minor`, `diminished`, `augmented`)

### Réponse

```json
{
  "root": "C",
  "triad_type": "major",
  "notes": ["C", "E", "G"],
  "positions": [
    {"string": 3, "fret": 0, "note": "C", "role": "root"},
    {"string": 2, "fret": 2, "note": "E", "role": "third"},
    {"string": 2, "fret": 0, "note": "G", "role": "fifth"}
  ]
}
```

## Développement

```bash
cargo test      # Tests unitaires
cargo build    # Compilation
cargo clippy   # Lint
```
