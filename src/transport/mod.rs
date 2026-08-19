pub mod hid;

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub path: String,
    pub manufacturer: String,
    pub product: String,
    pub vendor_id: u16,
    pub product_id: u16,
}
