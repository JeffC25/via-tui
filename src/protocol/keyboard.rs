use anyhow::{Context, Result, anyhow};

use super::constants::*;
use super::definition::Definition;
use super::kle::{self, Key, KeyKind};
use crate::transport::Transport;

#[derive(Debug)]
pub struct Keyboard {
    pub via_protocol: u16,
    pub vial_protocol: u32,
    pub keyboard_id: u64,
    pub definition: Definition,
    pub keys: Vec<Key>,
    pub layers: u8,
    pub rows: usize,
    pub cols: usize,
    // Keycodes indexed [layer * rows * cols + row * cols + col]
    keymap: Vec<u16>,
}

impl Keyboard {
    pub fn connect<T: Transport>(t: &mut T) -> Result<Self> {
        let via_protocol = fetch_via_protocol(t)?;
        let (vial_protocol, keyboard_id) = fetch_keyboard_id(t)?;
        let definition = fetch_definition(t)?;
        let layers = fetch_layer_count(t)?;

        let rows = definition.matrix.rows;
        let cols = definition.matrix.cols;
        let keys = kle::parse(&definition.layouts.keymap)?;
        let keymap = fetch_keymap(t, layers, rows, cols)?;

        Ok(Self {
            via_protocol,
            vial_protocol,
            keyboard_id,
            definition,
            keys,
            layers,
            rows,
            cols,
            keymap,
        })
    }

    pub fn name(&self) -> &str {
        self.definition.name.as_deref().unwrap_or("Vial Keyboard")
    }

    pub fn keycode(&self, layer: usize, row: usize, col: usize) -> u16 {
        if layer >= self.layers as usize || row >= self.rows || col >= self.cols {
            return 0;
        }
        let idx = layer * self.rows * self.cols + row * self.cols + col;
        self.keymap.get(idx).copied().unwrap_or(0)
    }

    pub fn matrix_keys(&self) -> impl Iterator<Item = (&Key, usize, usize)> {
        self.keys.iter().filter_map(|k| match k.kind {
            KeyKind::Matrix { row, col } => Some((k, row, col)),
            KeyKind::Encoder { .. } => None,
        })
    }
}

// VIA responses echo command in resp[0] and put payload from resp[1] on -- big-endian
// Vial-prefixed commands put payload starting at resp[0] -- little-endian
fn fetch_via_protocol<T: Transport>(t: &mut T) -> Result<u16> {
    let resp = t.send(&[CMD_VIA_GET_PROTOCOL_VERSION])?;
    Ok(u16::from_be_bytes([resp[1], resp[2]]))
}

fn fetch_keyboard_id<T: Transport>(t: &mut T) -> Result<(u32, u64)> {
    let resp = t.send(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_KEYBOARD_ID])?;
    let vial_protocol = u32::from_le_bytes(resp[0..4].try_into().unwrap());
    let keyboard_id = u64::from_le_bytes(resp[4..12].try_into().unwrap());
    Ok((vial_protocol, keyboard_id))
}

fn fetch_layer_count<T: Transport>(t: &mut T) -> Result<u8> {
    let resp = t.send(&[CMD_VIA_GET_LAYER_COUNT])?;
    Ok(resp[1])
}

fn fetch_definition<T: Transport>(t: &mut T) -> Result<Definition> {
    let resp = t.send(&[CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_SIZE])?;
    let size = u32::from_le_bytes(resp[0..4].try_into().unwrap()) as usize;
    if size == 0 {
        return Err(anyhow!("device reported empty layout definition"));
    }

    let mut payload = Vec::with_capacity(size);
    let mut block: u32 = 0;
    while payload.len() < size {
        let mut cmd = vec![CMD_VIA_VIAL_PREFIX, CMD_VIAL_GET_DEFINITION];
        cmd.extend_from_slice(&block.to_le_bytes());
        let resp = t.send(&cmd)?;
        payload.extend_from_slice(&resp);
        block += 1
    }
    payload.truncate(size);

    let mut json = Vec::new();
    lzma_rs::xz_decompress(&mut payload.as_slice(), &mut json)
        .context("failed to xz-decompress layout definition")?;
    serde_json::from_slice(&json).context("failed to parse layout definition JSON")
}

fn fetch_keymap<T: Transport>(t: &mut T, layers: u8, rows: usize, cols: usize) -> Result<Vec<u16>> {
    let size_bytes = layers as usize * rows * cols * 2;
    let mut buf = Vec::with_capacity(size_bytes);

    let mut offset = 0;
    while offset < size_bytes {
        let sz = (size_bytes - offset).min(BUFFER_FETCH_CHUNK);
        let off = offset as u16;
        let cmd = [
            CMD_VIA_KEYMAP_GET_BUFFER,
            (off >> 8) as u8,
            (off & 0xFF) as u8,
            sz as u8,
        ];
        let resp = t.send(&cmd)?;
        buf.extend_from_slice(&resp[4..4 + sz]);
        offset += sz;
    }
    debug_assert_eq!(buf.len(), size_bytes);

    let (pairs, _) = buf.as_chunks::<2>();
    let keymap = pairs.iter().map(|&p| u16::from_be_bytes(p)).collect();
    Ok(keymap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::keycodes;
    use crate::transport::mock::MockTransport;

    #[test]
    fn connects_and_decodes_mock() {
        let kb = Keyboard::connect(&mut MockTransport::new()).expect("connect");

        assert_eq!(kb.layers, 2);
        assert_eq!(kb.rows, 2);
        assert_eq!(kb.cols, 3);
        assert_eq!(kb.via_protocol, 9);
        assert_eq!(kb.vial_protocol, 6);
        assert_eq!(kb.matrix_keys().count(), 6);

        assert_eq!(keycodes::name(kb.keycode(0, 0, 0)), "A");
        assert_eq!(keycodes::name(kb.keycode(0, 0, 2)), "C");
        assert_eq!(keycodes::name(kb.keycode(0, 1, 0)), "D");
        assert_eq!(keycodes::name(kb.keycode(1, 0, 0)), "1");
        assert_eq!(keycodes::name(kb.keycode(1, 1, 2)), "Esc");
    }
}
