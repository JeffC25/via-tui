use anyhow::Result;

use super::{DeviceInfo, MSG_LEN, Transport};
use crate::protocol::constants::*;

const DEFINITION_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/mock_keyboard.json"
));

const MOCK_LAYERS: u8 = 2;
const MOCK_ROWS: usize = 2;
const MOCK_COLS: usize = 3;
const MOCK_VIAL_PROTOCOL: u32 = 6;
const MOCK_VIA_PROTOCOL: u16 = 9;
const MOCK_KEYBOARD_ID: u64 = 0xDEAD_BEEF_1234_5678;

pub struct MockTransport {
    keymap: Vec<u8>,
    definition_xz: Vec<u8>,
}

impl MockTransport {
    pub fn new() -> Self {
        let mut definition_xz = Vec::new();
        lzma_rs::xz_compress(&mut DEFINITION_JSON.as_bytes(), &mut definition_xz)
            .expect("compress mock definition");
        Self {
            keymap: build_keymap(),
            definition_xz,
        }
    }

    pub fn device_info() -> DeviceInfo {
        DeviceInfo {
            path: "mock".to_string(),
            manufacturer: "vial-tui".to_string(),
            product: "Mock Keyboard".to_string(),
            vendor_id: 0xFEED,
            product_id: 0x0001,
        }
    }
}

impl Default for MockTransport {
    fn default() -> Self {
        Self::new()
    }
}

fn build_keymap() -> Vec<u8> {
    // Layer 0: A B C / D E F
    // Layer 1: 1 2  / TRNS NO ESC
    let layers: [[u16; MOCK_ROWS * MOCK_COLS]; MOCK_LAYERS as usize] = [
        [0x04, 0x05, 0x06, 0x07, 0x08, 0x09],
        [0x1E, 0x1F, 0x20, 0x01, 0x00, 0x29],
    ];
    let mut buf = Vec::with_capacity(MOCK_LAYERS as usize * MOCK_ROWS * MOCK_COLS * 2);
    for layer in layers {
        for kc in layer {
            buf.extend_from_slice(&kc.to_be_bytes());
        }
    }
    buf
}

impl Transport for MockTransport {
    fn send(&mut self, cmd: &[u8]) -> Result<[u8; MSG_LEN]> {
        let mut resp = [0u8; MSG_LEN];
        match cmd.first().copied() {
            Some(CMD_VIA_GET_PROTOCOL_VERSION) => {
                resp[1..3].copy_from_slice(&MOCK_VIA_PROTOCOL.to_be_bytes());
            }
            Some(CMD_VIA_GET_LAYER_COUNT) => {
                resp[1] = MOCK_LAYERS;
            }
            Some(CMD_VIA_GET_KEYBOARD_VALUE) if cmd.get(1) == Some(&VIA_LAYOUT_OPTIONS) => {}
            Some(CMD_VIA_KEYMAP_GET_BUFFER) => {
                let offset = u16::from_be_bytes([cmd[1], cmd[2]]) as usize;
                let sz = cmd[3] as usize;
                for i in 0..sz {
                    resp[4 + i] = self.keymap.get(offset + i).copied().unwrap_or(0);
                }
            }
            Some(CMD_VIA_VIAL_PREFIX) => match cmd.get(1).copied() {
                Some(CMD_VIAL_GET_KEYBOARD_ID) => {
                    resp[0..4].copy_from_slice(&MOCK_VIAL_PROTOCOL.to_le_bytes());
                    resp[4..12].copy_from_slice(&MOCK_KEYBOARD_ID.to_le_bytes());
                }
                Some(CMD_VIAL_GET_SIZE) => {
                    resp[0..4].copy_from_slice(&(self.definition_xz.len() as u32).to_le_bytes());
                }
                Some(CMD_VIAL_GET_DEFINITION) => {
                    let block = u32::from_le_bytes([cmd[2], cmd[3], cmd[4], cmd[5]]) as usize;
                    let start = block * MSG_LEN;
                    for (i, slot) in resp.iter_mut().enumerate() {
                        if let Some(b) = self.definition_xz.get(start + i) {
                            *slot = *b
                        }
                    }
                }
                _ => {}
            },
            _ => {}
        }
        Ok(resp)
    }
}
