use embedded_graphics::draw_target::DrawTarget;

pub mod editor;
pub mod fw_update;
pub(crate) mod thermal_data;

pub(crate) mod device_info;
pub(crate) mod horizon;
pub(crate) mod info;
pub(crate) mod menu;
pub(crate) mod sprites;
pub(crate) mod vario;
pub(crate) mod viewable;

use crate::{
    model::{BaseDisplay, CoreModel, Overlay1Display, Overlay2Display, OverlayMode},
    utils::Colors,
    view::{
        device_info::DeviceInfo, editor::Edit, fw_update::SwUpdate, horizon::Horizon,
        info::InfoView, menu::MenuView, vario::Vario,
    },
    CoreError, DrawImage,
};

// Debug build runs at 10 Hz
#[cfg(debug_assertions)]
pub const FRAME_RATE: u32 = 10;

// Release build runs at 30 Hz
#[cfg(not(debug_assertions))]
pub const FRAME_RATE: u32 = 20;

#[derive(PartialEq)]
enum BaseView {
    Vario(Vario),
    Horizon(Horizon),
    DeviceInfo(DeviceInfo),
}

#[derive(PartialEq)]
enum OverlayView {
    Edit(Edit),
    MenuView(MenuView),
    InfoView(InfoView),
    SwUpade(SwUpdate),
}

pub struct CoreView<D>
where
    D: DrawTarget<Color = Colors, Error = CoreError> + DrawImage,
{
    pub display: D,
    base_view: BaseView,
    overlay_view: Option<OverlayView>,
    overlay_mode: OverlayMode,
    core_model: CoreModel,
    core_model_1s: CoreModel,
    last_base_display: BaseDisplay,
}

impl<D> CoreView<D>
where
    D: DrawTarget<Color = Colors, Error = CoreError> + DrawImage,
{
    pub fn new(display: D, cm: &CoreModel) -> Self {
        let base_view = BaseView::Vario(Vario::new());
        let cm = *cm;
        CoreView {
            display,
            base_view,
            overlay_view: None,
            overlay_mode: OverlayMode::Fullscreen,
            core_model: cm,
            core_model_1s: cm,
            last_base_display: BaseDisplay::Vario,
        }
    }

    pub fn prepare(&mut self, cm: &mut CoreModel) {
        // interpolate climb rate
        cm.interpolate_climb_rate();

        // take a snapshot
        self.core_model = *cm;

        // every second take another snapshop
        if cm.control.alive_ticks.is_multiple_of(10)
            && cm.control.alive_ticks != self.core_model_1s.control.alive_ticks
        {
            self.core_model_1s = *cm;
        }

        // set the orientation
        self.display.set_rotation(cm.control.rotation);

        if cm.config.base_display != self.last_base_display {
            self.last_base_display = cm.config.base_display;

            self.base_view = match cm.config.base_display {
                BaseDisplay::Horizon => BaseView::Horizon(Horizon::new()),
                BaseDisplay::DeviceInfo => BaseView::DeviceInfo(DeviceInfo::new()),
                _ => BaseView::Vario(Vario::new()),
            };
        }

        (self.overlay_view, self.overlay_mode) = match cm.config.overlay2_display {
            Overlay2Display::Editor(mode) => (Some(OverlayView::Edit(Edit::new(cm, mode))), mode),
            Overlay2Display::None => match cm.config.overlay1_display {
                Overlay1Display::Editor(mode) => {
                    (Some(OverlayView::Edit(Edit::new(cm, mode))), mode)
                }
                Overlay1Display::Menu(mode) => {
                    (Some(OverlayView::MenuView(MenuView::new(mode))), mode)
                }
                Overlay1Display::FwUpload(mode) => {
                    (Some(OverlayView::SwUpade(SwUpdate::new())), mode)
                }
                Overlay1Display::Info(mode) => (
                    InfoView::new(cm.config.type_of_info).map(OverlayView::InfoView),
                    mode,
                ),
                Overlay1Display::None => (None, OverlayMode::Fullscreen),
            },
        };
    }

    pub fn draw(&mut self) -> Result<(), CoreError> {
        if self.overlay_view.is_none() || self.overlay_mode == OverlayMode::CircleArea {
            match &mut self.base_view {
                BaseView::Vario(vario) => {
                    vario.draw(&mut self.display, &self.core_model, &self.core_model_1s)?
                }
                BaseView::Horizon(horizon) => horizon.draw(&mut self.display, &self.core_model)?,
                BaseView::DeviceInfo(device_info) => {
                    device_info.draw(&mut self.display, &self.core_model, &self.core_model_1s)?
                }
            }
        }

        if let Some(secondary_view) = &mut self.overlay_view {
            match secondary_view {
                OverlayView::Edit(edit) => edit.draw(&mut self.display, &self.core_model)?,
                OverlayView::MenuView(menu) => menu.draw(&mut self.display, &self.core_model)?,
                OverlayView::InfoView(info_view) => {
                    info_view.draw(&mut self.display, &self.core_model)?
                }
                OverlayView::SwUpade(sw_update) => {
                    sw_update.draw(&mut self.display, &self.core_model)?
                }
            }
        }
        Ok(())
    }
}
