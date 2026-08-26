pub mod hid;
pub mod mock;

use anyhow::Result;

// Every QMK command/response is 32 bytes
// See: https://github.com/vial-kb/vial-qmk/blob/vial/tmk_core/protocol/usb_descriptor.h
pub const MSG_LEN: usize = 32;
pub trait Transport {
    fn send(&mut self, cmd: &[u8]) -> Result<[u8; MSG_LEN]>;
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: String,
    pub manufacturer: String,
    pub product: String,
    pub vendor_id: u16,
    pub product_id: u16,
}

impl DeviceInfo {
    pub fn title(&self) -> String {
        format!("{} {}", self.manufacturer, self.product_id)
            .trim()
            .to_string()
    }
}
