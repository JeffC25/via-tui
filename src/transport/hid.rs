use anyhow::{Context, Result, anyhow};
use hidapi::{HidApi, HidDevice};

use super::{DeviceInfo};

// See: https://github.com/vial-kb/vial-qmk/blob/vial/tmk_core/protocol/usb_descriptor_common.h
const RAWHID_USAGE_PAGE: u16 = 0xFF60;
const RAWHID_USAGE: u16 = 0x61;
const VIAL_SERIAL_MAGIC: &str = "vial:f64c2b3c";

pub fn enumerate() -> Result<Vec<DeviceInfo>> {
    let api = HidApi::new().context("failed to initialize hidapi")?;
    let mut devices = Vec::new();
    for dev in api.device_list() {
        if dev.usage_page() != RAWHID_USAGE_PAGE || dev.usage() != RAWHID_USAGE {
            continue;
        }
        let is_vial: bool = dev
            .serial_number()
            .map(|s| s.contains(VIAL_SERIAL_MAGIC))
            .unwrap_or(false);
        if !is_vial {
            continue;
        }
        devices.push(DeviceInfo {
            path: dev.path().to_string_lossy().into_owned(),
            manufacturer: dev.manufacturer_string().unwrap_or_default().to_string(),
            product: dev.product_string().unwrap_or_default().to_string(),
            vendor_id: dev.vendor_id(),
            product_id: dev.product_id(),
        });
    }
    Ok(devices)
}

#[derive(Debug)]
pub struct HidTransport {
    pub device: HidDevice,
}

impl HidTransport {
    pub fn open(info: &DeviceInfo) -> Result<Self> {
        let api = HidApi::new().context("failed to initialize hidapi")?;
        let path = std::ffi::CString::new(info.path.clone())
            .map_err(|_| anyhow!("device path contains an interior NUL Byte"))?;
        let device = api
            .open_path(&path)
            .with_context(|| format!("failed to open device{}", info.path))?;
        Ok(Self { device })
    }
}
