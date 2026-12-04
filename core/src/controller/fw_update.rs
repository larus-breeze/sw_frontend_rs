use crate::{
    model::{CoreModel, DisplayActive},
    utils::DeviceEvent,
    CanFrame, CoreController, Frame, GenericFrame, GenericId, IdleEvent, KeyEvent, ResetReason,
};

use can_update::{Payload, ReceivingAction, ReceivingDevice, ReceivingState};

pub struct FwUpdateController {
    pub rdevice: ReceivingDevice,
}

impl FwUpdateController {
    pub fn new(cm: &CoreModel) -> Self {
        FwUpdateController {
            rdevice: ReceivingDevice::new(cm.config.uuid),
        }
    }
}

impl CoreController {
    pub fn bintrans_process_frame(&mut self, cm: &mut CoreModel, frame: &GenericFrame) {
        let payload = Payload {
            len: frame.can_frame.len,
            data: frame.can_frame.data,
        };
        let _ = self
            .fw_update_control
            .rdevice
            .on_payload(payload, cm.alive_ms());
        self.bintrans_action(cm);
    }

    pub fn bintrans_flash_completed(&mut self, cm: &mut CoreModel, success: bool) {
        let _ = self
            .fw_update_control
            .rdevice
            .flash_completed(success, cm.alive_ms());
        self.bintrans_action(cm);
    }

    pub fn bintrans_tick(&mut self, cm: &mut CoreModel) {
        let _ = self.fw_update_control.rdevice.tick(cm.alive_ms());
        match self.fw_update_control.rdevice.state() {
            ReceivingState::WaitingRestart => {
                let _ = self.fw_update_control.rdevice.request_restart();
            }
            ReceivingState::Failed => cm.fw_update.state = DeviceEvent::UploadFailed,
            _ => (),
        }
        self.bintrans_action(cm);
    }

    pub fn bintrans_action(&mut self, cm: &mut CoreModel) {
        while let Some(action) = self.fw_update_control.rdevice.next_action() {
            match action {
                ReceivingAction::SendPayload(payload) => {
                    let frame = Frame::generic(
                        CanFrame::from_slice(0, payload.as_slice().unwrap()),
                        GenericId::BinaryTransferRD as u16,
                    );
                    let _ = self.p_tx_frames.enqueue(frame);
                }
                ReceivingAction::EraseFlash { image_size } => {
                    cm.fw_update.image_size = image_size;
                    cm.fw_update.uploaded = 0;
                    cm.fw_update.state = DeviceEvent::PrepareFwUpload;
                    cm.config.last_display_active = cm.config.display_active;
                    cm.config.display_active = DisplayActive::FirmwareUpdate;
                    let _ = self
                        .queue_to_idle_task
                        .enqueue(IdleEvent::FlashErase(image_size));
                }
                ReceivingAction::WriteFlash { offset, length } => {
                    // unsafe is ok: can_rec_device ist statically alocated
                    cm.fw_update.uploaded = offset + length as u32;
                    cm.fw_update.state = DeviceEvent::UploadInProgress;
                    let data: &'static [u8] = unsafe {
                        core::mem::transmute(self.fw_update_control.rdevice.block_data())
                    };
                    let _ = self
                        .queue_to_idle_task
                        .enqueue(IdleEvent::FlashWrite(offset, &data[..length]));
                }
                ReceivingAction::VerifyImage { expected_crc } => {
                    cm.fw_update.state = DeviceEvent::UploadFinished;
                    let val = IdleEvent::FlashCheckCrc(cm.fw_update.image_size, expected_crc);
                    let _ = self.queue_to_idle_task.enqueue(val);
                }
                ReceivingAction::RestartDevice => {
                    cm.fw_update.state = DeviceEvent::UploadFinished;
                    let val = IdleEvent::ResetDevice(ResetReason::DoUpdate);
                    let _ = self.queue_to_idle_task.enqueue(val);
                }
            }
        }
    }
}

pub fn key_action(key_event: &mut KeyEvent, cm: &mut CoreModel, _cc: &mut CoreController) {
    if cm.config.display_active == DisplayActive::FirmwareUpdate {
        if cm.fw_update.state == DeviceEvent::UploadFailed && *key_event == KeyEvent::BtnEnc {
            // accept error message
            cm.fw_update.state = DeviceEvent::UploadFinished;
            cm.config.display_active = cm.config.last_display_active;
        }
        // in firmware update mode all ohter display apps are blocked
        *key_event = KeyEvent::NoEvent;
    }
}
