use crate::transport::hid::{self, HidTransport};

mod protocol;
mod transport;

fn main() {
    let devices = hid::enumerate().unwrap_or_default();
    for dev in devices {
        println!("{:?}", dev);
        let opened_dev = HidTransport::open(&dev).unwrap();
        println!("{:#?}", opened_dev.device.get_device_info());
    }
}
