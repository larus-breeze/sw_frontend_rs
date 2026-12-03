use super::viewable::dialog_box::DialogBox;
use crate::{model::CoreModel, tformat, utils::Colors, CoreError, DeviceEvent, DrawImage};

use embedded_graphics::{draw_target::DrawTarget, geometry::Point};
use embedded_graphics::{
    prelude::*,
    primitives::{Line, PrimitiveStyle},
};

#[derive(PartialEq)]
pub struct SwUpdate {}

impl SwUpdate {
    pub fn new(_update_state: DeviceEvent) -> SwUpdate {
        SwUpdate {}
    }

    pub fn draw<D>(&self, display: &mut D, cm: &CoreModel) -> Result<(), CoreError>
    where
        D: DrawTarget<Color = Colors, Error = CoreError> + DrawImage,
    {
        let mut dialog_box = DialogBox::new(
            "FW Update",
            cm.palette().list_edit.background,
            cm.palette().list_edit.header,
            cm.palette().list_edit.header,
            cm.palette().list_edit.item,
        );

        let text = match cm.fw_update.state {
            DeviceEvent::PrepareFwUpload => tformat!(100, "Preparing\nUpload"),
            DeviceEvent::UploadInProgress => tformat!(100, "Upload\nin Progress"),
            DeviceEvent::UploadFinished => tformat!(100, "Upload\nfinished"),
            DeviceEvent::UploadFailed => tformat!(100, "Upload\nfailed"),
            DeviceEvent::Installing | DeviceEvent::FwAvailable(_) => {
                tformat!(100, "Installing\nDo NOT power\noff device")
            }
            _ => tformat!(100, "Not used"),
        }
        .unwrap();

        dialog_box.draw(
            display,
            cm.device_const.sizes.display.height,
            cm.device_const.sizes.display.width,
            text.as_str(),
            &cm.device_const.big_font,
        )?;

        let x_end = if cm.fw_update.image_size == 0 {
            0
        } else {
            (cm.fw_update.uploaded as f32 / cm.fw_update.image_size as f32
                * cm.device_const.sizes.display.width as f32) as i32
        };
        let y = cm.device_const.sizes.display.center.y * 12 / 10;
        let stroke_color = cm.palette().list_edit.frame;
        Line::new(Point::new(0, y), Point::new(x_end, y))
            .into_styled(PrimitiveStyle::with_stroke(stroke_color, 10))
            .draw(display)
    }
}
