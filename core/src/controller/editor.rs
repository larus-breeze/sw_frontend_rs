use crate::{
    basic_config::SECTION_EDITOR_TIMEOUT,
    controller::{close_menu_display, helpers::IntToDuration, KeyEvent, Timer},
    model::{editable::*, BaseDisplay, Overlay1Display, Overlay2Display, OverlayMode},
    persist,
    utils::TString,
    utils::Variant,
    CoreController, CoreModel, Echo, Editable, PersistenceId,
};
use num::clamp;

fn edit_cmd_content(
    _cm: &mut CoreModel,
    _cc: &mut CoreController,
    key_event: &mut KeyEvent,
    _target: Editable,
    _params: &CmdParams,
) {
    // There is nothing to do here, Cmd is sent when activating
    *key_event = KeyEvent::NoEvent
}

fn edit_date_content(
    cm: &mut CoreModel,
    cc: &mut CoreController,
    key_event: &mut KeyEvent,
    target: Editable,
    params: &DateParams,
) {
    if params.is_active {
        if let Content::Date(Some(mut date)) = cm.control.editor.content {
            if date >= params.min && date <= params.max {
                match key_event {
                    KeyEvent::Rotary2Left => date.add_days(params.small_inc_minus as i32),
                    KeyEvent::Rotary2Right => date.add_days(params.small_inc_plus as i32),
                    KeyEvent::Rotary1Left => date.add_days(params.big_inc_minus as i32),
                    KeyEvent::Rotary1Right => date.add_days(params.big_inc_plus as i32),
                    KeyEvent::BtnEnc => (),
                    _ => return,
                }
            } else {
                if *key_event == KeyEvent::BtnEnc {
                    return;
                } else {
                    date = params.min;
                }
            }
            let date = clamp(date, params.min, params.max);
            let content = Content::Date(Some(date));
            cm.control.editor.content = content;
            target.set_content(cm, cc, content);
        }
    }
    *key_event = KeyEvent::NoEvent;
}

fn edit_enum_content(
    cm: &mut CoreModel,
    cc: &mut CoreController,
    key_event: &mut KeyEvent,
    target: Editable,
    params: &EnumParams,
) {
    if let Content::Enum(val) = cm.control.editor.content {
        let mut idx = MAX_ENUM_VARIANTS as isize;
        let mut max = 0_isize;
        while idx > 0 {
            idx -= 1;
            if max == 0 && !params.variants[idx as usize].is_empty() {
                max = idx;
            }
            if val.as_str() == params.variants[idx as usize] {
                break;
            }
        }
        match key_event {
            KeyEvent::Rotary2Left => idx -= 1,
            KeyEvent::Rotary2Right => idx += 1,
            KeyEvent::BtnEnc => (),
            _ => return,
        }
        let idx = clamp(idx, 0, max) as usize;
        let val = TString::<16>::from_str(params.variants[idx]);
        let content = Content::Enum(val);
        cm.control.editor.content = content;
        target.set_content(cm, cc, content);
        *key_event = KeyEvent::NoEvent
    }
}

fn edit_f32_content(
    cm: &mut CoreModel,
    cc: &mut CoreController,
    key_event: &mut KeyEvent,
    target: Editable,
    params: &F32Params,
) {
    if let Content::F32(opt_val) = cm.control.editor.content {
        if let Some(mut val) = opt_val {
            match key_event {
                KeyEvent::Rotary2Left => val -= params.small_inc,
                KeyEvent::Rotary2Right => val += params.small_inc,
                KeyEvent::Rotary1Left => val -= params.big_inc,
                KeyEvent::Rotary1Right => val += params.big_inc,
                KeyEvent::BtnEnc => (),
                _ => return,
            }
            let val = clamp(val, params.min, params.max);
            let content = Content::F32(Some(val));
            cm.control.editor.content = content;
            target.set_content(cm, cc, content);
        }
        *key_event = KeyEvent::NoEvent
    }
}

fn edit_list_content(
    cm: &mut CoreModel,
    cc: &mut CoreController,
    key_event: &mut KeyEvent,
    target: Editable,
    params: &ListParams,
) {
    if let Content::List(mut val) = cm.control.editor.content {
        match key_event {
            KeyEvent::Rotary2Left => val -= 1,
            KeyEvent::Rotary2Right => val += 1,
            KeyEvent::Rotary1Left => val -= 10,
            KeyEvent::Rotary1Right => val += 10,
            KeyEvent::BtnEnc => (),
            _ => return,
        }
        let val = clamp(val, 0, params.max);
        let content = Content::List(val);
        cm.control.editor.content = content;
        target.set_content(cm, cc, content);
        *key_event = KeyEvent::NoEvent
    }
}

pub fn key_action(key_event: &mut KeyEvent, cm: &mut CoreModel, cc: &mut CoreController) {
    if cm.control.editor.active {
        match key_event {
            KeyEvent::BtnEnc => {
                cm.control.editor.enter_pushed = true;
                let _ = cc.scheduler.stop(Timer::CloseEditFrame, true); // finish edit session
            }
            KeyEvent::BtnEncS3 => {
                let _ = cc.scheduler.stop(Timer::CloseEditFrame, true); // finish edit session
                close_menu_display(cm, cc); // close also menu and return to standard display
                *key_event = KeyEvent::NoEvent;
            }
            _ => cc
                .scheduler
                .after(crate::Timer::CloseEditFrame, SECTION_EDITOR_TIMEOUT.secs()),
        }

        let target = cm.control.editor.target;

        // change volume and mc cready independently of the selection
        match target {
            Editable::Volume
                if *key_event == KeyEvent::Rotary1Left || *key_event == KeyEvent::Rotary1Right =>
            {
                activate_editable(Editable::McCready, cm, cc);
                *key_event = KeyEvent::NoEvent;
            }
            Editable::McCready
                if *key_event == KeyEvent::Rotary2Left || *key_event == KeyEvent::Rotary2Right =>
            {
                activate_editable(Editable::Volume, cm, cc);
                *key_event = KeyEvent::NoEvent;
            }
            _ => (),
        }

        match cm.control.editor.params {
            Params::Date(params) => edit_date_content(cm, cc, key_event, target, &params),
            Params::Enum(params) => edit_enum_content(cm, cc, key_event, target, &params),
            Params::String(_) => (),
            Params::List(params) => edit_list_content(cm, cc, key_event, target, &params),
            Params::F32(params) => edit_f32_content(cm, cc, key_event, target, &params),
            Params::Cmd(params) => edit_cmd_content(cm, cc, key_event, target, &params),
        }
    }

    if !cm.control.editor.active && cm.config.overlay1_display == Overlay1Display::None {
        match key_event {
            KeyEvent::Rotary1Left | KeyEvent::Rotary1Right => {
                if cm.config.base_display != BaseDisplay::DeviceInfo {
                    activate_editable(Editable::McCready, cm, cc);
                    *key_event = KeyEvent::NoEvent;
                }
            }
            KeyEvent::Rotary2Left | KeyEvent::Rotary2Right => {
                if cm.config.base_display != BaseDisplay::DeviceInfo {
                    activate_editable(Editable::Volume, cm, cc);
                    *key_event = KeyEvent::NoEvent;
                }
            }
            KeyEvent::BtnEncPlusRotary2Left => {
                let display_active = match cm.config.base_display {
                    BaseDisplay::Horizon => BaseDisplay::Vario,
                    BaseDisplay::DeviceInfo => BaseDisplay::Horizon,
                    _ => BaseDisplay::DeviceInfo,
                };
                persist::persist_set(
                    cc,
                    cm,
                    Variant::U32(display_active as u32),
                    PersistenceId::Display,
                    Echo::None,
                );
            }
            KeyEvent::BtnEncPlusRotary2Right => {
                let display_active = match cm.config.base_display {
                    BaseDisplay::Horizon => BaseDisplay::DeviceInfo,
                    BaseDisplay::DeviceInfo => BaseDisplay::Vario,
                    _ => BaseDisplay::Horizon,
                };
                persist::persist_set(
                    cc,
                    cm,
                    Variant::U32(display_active as u32),
                    PersistenceId::Display,
                    Echo::None,
                );
            }
            KeyEvent::Btn1 => activate_editable(Editable::McCready, cm, cc),
            KeyEvent::Btn2 => activate_editable(Editable::WaterBallast, cm, cc),
            KeyEvent::Btn3 => activate_editable(Editable::PilotWeight, cm, cc),
            _ => (),
        }
    }
}

pub fn activate_editable(editable: Editable, cm: &mut CoreModel, cc: &mut CoreController) {
    cm.control.editor.target = editable;
    cm.control.editor.params = editable.params(cm);
    cm.control.editor.content = editable.content(cm, cc);
    cm.control.editor.enter_pushed = false;
    cm.control.editor.active = true;
    match cm.config.overlay1_display {
        Overlay1Display::Menu(_) => {
            cm.config.overlay2_display = Overlay2Display::Editor(OverlayMode::Fullscreen)
        }
        _ => {
            cm.config.overlay2_display = Overlay2Display::None;
            let mode = cm.device_const.misc.overlay_mode;
            cm.control.editor.mode = mode;
            cm.config.overlay1_display = Overlay1Display::Editor(mode)
        }
    }

    cc.scheduler
        .after(crate::Timer::CloseEditFrame, SECTION_EDITOR_TIMEOUT.secs());

    // a command is executed when activating it - not during edit session
    if let Params::Cmd(_content) = cm.control.editor.params {
        editable.set_content(cm, cc, cm.control.editor.content);
    }
}

pub fn close_edit_frame(cm: &mut CoreModel, _cc: &mut CoreController) {
    // Close Editor if open
    cm.control.editor.active = false;
    match cm.config.overlay2_display {
        Overlay2Display::Editor(_) => cm.config.overlay2_display = Overlay2Display::None,
        _ => cm.config.overlay1_display = Overlay1Display::None,
    }
}

#[derive(Clone, Copy)]
pub struct Editor {
    pub target: Editable,
    pub mode: OverlayMode,
    pub active: bool,
    pub params: Params,
    pub content: Content,
    pub enter_pushed: bool,
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            target: Editable::None,
            mode: OverlayMode::Fullscreen,
            active: false,
            params: Params::String(StringParams {
                content: TString::<16>::from_str(""),
            }),
            content: Content::String(TString::new()),
            enter_pushed: false,
        }
    }

    pub fn get_head_line(&self) -> &'static str {
        self.target.name()
    }

    pub fn get_value_line(&self, cm: &CoreModel) -> TString<20> {
        self.target.content_as_str(self.content, cm)
    }
}
