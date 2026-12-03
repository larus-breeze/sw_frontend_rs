use crate::{CanFrame, CoreController, Frame, GenericFrame, GenericId, IdleEvent, model::CoreModel, ResetReason, utils::DeviceEvent};

use can_update::{Payload, ReceivingAction, ReceivingDevice, ReceivingState};

pub struct FwUpdateController {
    pub image_size: u32,
    pub rdevice: ReceivingDevice,
}

impl FwUpdateController {
    pub fn new(cm: &CoreModel) -> Self {
        FwUpdateController {
            image_size: 0,
            rdevice: ReceivingDevice::new(cm.config.uuid)
        }
    }

    pub fn device_action(&mut self, cm: &mut CoreModel, _device_event: &DeviceEvent) {
        cm.control.firmware_update_state = DeviceEvent::UploadInProgress;
    }
}

impl CoreController {
    pub fn bintrans_process_frame(&mut self, cm: &CoreModel, frame: &GenericFrame) {
        let payload = Payload {
            len: frame.can_frame.len, 
            data: frame.can_frame.data,
        };
        let _ = self.fw_update_control.rdevice.on_payload(payload, cm.alive_ms());
        self.bintrans_action(cm);
    }

    pub fn bintrans_flash_completed(&mut self, cm: &CoreModel, success: bool) {
        let _ = self.fw_update_control.rdevice.flash_completed(success, cm.alive_ms());
        self.bintrans_action(cm);
    }

    pub fn bintrans_tick(&mut self, cm: &CoreModel) {
        let _ = self.fw_update_control.rdevice.tick(cm.alive_ms());
        if self.fw_update_control.rdevice.state() == ReceivingState::WaitingRestart {
            let _ = self.fw_update_control.rdevice.request_restart();
        }
        self.bintrans_action(cm);
    }

    pub fn bintrans_action(&mut self, _cm: &CoreModel) {
        while let Some(action) = self.fw_update_control.rdevice.next_action() {
            match action {
                ReceivingAction::SendPayload(payload) => {
                    let frame = Frame::generic(
                        CanFrame::from_slice(0, payload.as_slice().unwrap()),
                        GenericId::BinaryTransferRD as u16
                    );
                    let _ = self.p_tx_frames.enqueue(frame);
                }
                ReceivingAction::EraseFlash { image_size } => {
                    self.fw_update_control.image_size = image_size;
                    let _ = self.queue_to_idle_task.enqueue(IdleEvent::FlashErase(image_size));
                }
                ReceivingAction::WriteFlash { offset, length } => {
                    // unsafe is ok: can_rec_device ist statically alocated
                    let data: &'static [u8] = unsafe { core::mem::transmute(self.fw_update_control.rdevice.block_data()) };
                    let _ = self.queue_to_idle_task.enqueue(IdleEvent::FlashWrite(offset, &data[..length]));
                }
                ReceivingAction::VerifyImage { expected_crc } => {
                    let val = IdleEvent::FlashCheckCrc(self.fw_update_control.image_size, expected_crc);
                    let _ = self.queue_to_idle_task.enqueue(val);
                }
                ReceivingAction::RestartDevice => {
                    let val = IdleEvent::ResetDevice(ResetReason::DoUpdate);
                    let _ = self.queue_to_idle_task.enqueue(val);
                }
            }
        }
    }
}

