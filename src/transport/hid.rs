use anyhow::{Context, Result, anyhow};
use hidapi::{HidApi, HidDevice};

use super::{DeviceInfo, MSG_LEN, Transport};

// See: https://github.com/vial-kb/vial-qmk/blob/vial/tmk_core/protocol/usb_descriptor_common.h
const RAWHID_USAGE_PAGE: u16 = 0xFF60;
const RAWHID_USAGE: u16 = 0x61;

// See: https://github.com/vial-kb/vial-qmk/blob/vial/builddefs/build_vial.mk
const VIAL_SERIAL_MAGIC: &str = "vial:f64c2b3c";

const READ_TIMEOUT_MS: i32 = 500;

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

impl Transport for HidTransport {
    fn send(&mut self, cmd: &[u8]) -> Result<[u8; MSG_LEN]> {
        if cmd.len() > MSG_LEN {
            return Err(anyhow!("command exceeds {MSG_LEN} bytes"));
        }

        // Wire format: leading 0x00 report ID, then the zero-padded payload
        let mut out = [0u8; MSG_LEN + 1];
        out[1..1 + cmd.len()].copy_from_slice(cmd);
        let written = self.device.write(&out).context("HID write failed")?;
        if written != out.len() {
            return Err(anyhow!("short HID write: {written} of {}", out.len()));
        }
        
        let mut buf = [0u8; MSG_LEN];
        let read = self
            .device
            .read_timeout(&mut buf, READ_TIMEOUT_MS)
            .context("HID read failed")?;

        if read == 0 {
            return Err(anyhow!("timed out waiting for device response"));
        }
        Ok(buf)
    }
}
