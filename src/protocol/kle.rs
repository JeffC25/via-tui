use anyhow::{anyhow, Result};

#[derive(Debug, Clone)]
pub struct Key {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub kind: KeyKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    Matrix { row: usize, col: usize},
    Encoder { idx: usize, dir: usize}
}

pub(crate) fn parse(keymap: &serde_json::Value) -> Result<Vec<Key>> {
    let rows = keymap
        .as_array()
        .ok_or_else(|| anyhow!("KLE keymap is not an array"))?;

    let mut keys = Vec::new();
    // Cursor in key units; w/h reset after each key; x resets at row end
    let (mut x, mut y) = (0.0f64, 0.0f64);
    let (mut w, mut h) = (1.0f64, 1.0f64);

    for row in rows {
        let Some(items) = row.as_array() else {
            continue;
        };
        for item in items {
            match item {
                serde_json::Value::String(label) => {
                    if let Some(kind) = parse_label(label) {
                        keys.push(Key { x, y, w, h, kind })
                    }
                    x += w;
                    w = 1.0;
                    h = 1.0;
                }
                serde_json::Value::Object(props) => {
                    if let Some(dx) = props.get("x").and_then(|v| v.as_f64()) {
                        x += dx;
                    }
                    if let Some(dy) = props.get("y").and_then(|v| v.as_f64()) {
                        y += dy;
                    }
                    if let Some(nw) = props.get("w").and_then(|v| v.as_f64()) {
                        w += nw;
                    }
                    if let Some(nh) = props.get("h").and_then(|v| v.as_f64()) {
                        h += nh;
                    }
                }
                _ => {}
            }
        }
        y += 1.0;
        x = 0.0;
    }

    Ok(keys)
}

// Primary label token holds "row,col" (or "idx,dir" for keys also carrying an "e" token)
fn parse_label(label: &str) -> Option<KeyKind> {
    let parts: Vec<&str> = label.split('\n').collect();
    let primary = parts.first().copied().unwrap_or("");
    let (a, b) = primary.split_once(',')?;
    let a: usize = a.trim().parse().ok()?;
    let b: usize = b.trim().parse().ok()?;

    if parts.iter().any(|p| p.trim() == "e") {
        Some(KeyKind::Encoder { idx: a, dir: b})
    } else {
        Some(KeyKind::Matrix { row: a, col: b})
    }
}
