use crate::DeviceEvent;

/// Metastructure for calculated or set values
#[derive(Copy, Clone)]
pub struct FwUpdate {
    /// DeviceEvent::FwAvailable, PrepareFwUpload, ...
    pub state: DeviceEvent,
    pub image_size: u32,
    pub uploaded: u32,
}

impl Default for FwUpdate {
    fn default() -> Self {
        FwUpdate {
            state: DeviceEvent::UploadFinished,
            image_size: 0,
            uploaded: 0,
        }
    }
}
