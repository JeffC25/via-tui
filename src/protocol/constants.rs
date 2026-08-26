// VIA command IDs pls Vial's sub-commands sent behind 0xFE prefix
// See: https://github.com/qmk/qmk_firmware/blobl/master/quantum/via.h
pub const CMD_VIA_GET_PROTOCOL_VERSION: u8 = 0x01;
pub const CMD_VIA_GET_KEYBOARD_VALUE: u8 = 0x02;
pub const CMD_VIA_GET_LAYER_COUNT: u8 = 0x11;
pub const CMD_VIA_KEYMAP_GET_BUFFER: u8 = 0x12;
pub const CMD_VIA_VIAL_PREFIX: u8 = 0xFE;

pub const VIA_LAYOUT_OPTIONS: u8 = 0x02;

// See: https://github.com/vial-kb/vial-qmk/blob/vial/quantum/vial.c
pub const CMD_VIAL_GET_KEYBOARD_ID: u8 = 0x00;
pub const CMD_VIAL_GET_SIZE: u8 = 0x01;
pub const CMD_VIAL_GET_DEFINITION: u8 = 0x02;

// 32-byte response minus 4-byte header
pub const BUFFER_FETCH_CHUNK: usize = 28;
