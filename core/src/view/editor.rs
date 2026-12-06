use crate::{
    model::{CoreModel, OverlayMode},
    utils::{Colors, TString},
    view::viewable::circle_area::draw_info,
    CoreError, DrawImage,
};

use embedded_graphics::{
    prelude::*,
    primitives::{PrimitiveStyleBuilder, Rectangle},
};
use u8g2_fonts::types::{FontColor, HorizontalAlignment, VerticalPosition};

#[derive(PartialEq)]
pub struct Edit {
    name_str: &'static str,
    val_str: TString<20>,
    mode: OverlayMode,
}

impl Edit {
    pub fn new(cm: &CoreModel, mode: OverlayMode) -> Edit {
        Edit {
            name_str: cm.control.editor.get_head_line(),
            val_str: cm.control.editor.get_value_line(cm),
            mode,
        }
    }

    pub fn draw<D>(&mut self, display: &mut D, cm: &CoreModel) -> Result<(), CoreError>
    where
        D: DrawTarget<Color = Colors, Error = CoreError> + DrawImage,
    {
        self.val_str = cm.control.editor.get_value_line(cm);

        match self.mode {
            OverlayMode::CircleArea => draw_info(
                display,
                cm,
                self.name_str,
                self.val_str.as_str(),
                Some(cm.palette().list_edit.value),
            ),
            OverlayMode::Fullscreen => self.draw_rectangle_editor(display, cm, true),
        }
    }

    fn draw_rectangle_editor<D>(
        &self,
        display: &mut D,
        cm: &CoreModel,
        fullscreen: bool,
    ) -> Result<(), CoreError>
    where
        D: DrawTarget<Color = Colors, Error = CoreError> + DrawImage,
    {
        let d_sizes = &cm.device_const.sizes.display;
        if fullscreen {
            display.clear(cm.palette().list_edit.background)?;
        } else {
            let style = PrimitiveStyleBuilder::new()
                .stroke_color(cm.palette().list_edit.frame)
                .stroke_width(2)
                .fill_color(cm.palette().list_edit.background)
                .build();

            let d_sizes = &cm.device_const.sizes.display;
            let width = d_sizes.width * 80 / 100;
            let height = d_sizes.height * 50 / 100;

            Rectangle::with_center(d_sizes.screen_center, Size::new(width, height))
                .into_styled(style)
                .draw(display)?;
        };

        let delta_y = cm.device_const.sizes.display.height as i32 / 15;
        cm.device_const.big_font.render_aligned(
            self.name_str,
            d_sizes.screen_center + Point::new(0, -delta_y),
            VerticalPosition::Center,
            HorizontalAlignment::Center,
            FontColor::Transparent(cm.palette().list_edit.name),
            display,
        )?;

        cm.device_const.big_font.render_aligned(
            self.val_str.as_str(),
            d_sizes.screen_center + Point::new(0, delta_y),
            VerticalPosition::Center,
            HorizontalAlignment::Center,
            FontColor::Transparent(cm.palette().list_edit.value),
            display,
        )?;
        Ok(())
    }
}
