use crate::{
    basic_config::MENU_TIMEOUT,
    controller::{editor, helpers::IntToDuration, KeyEvent, OverlayMode, Timer},
    model::{
        menu::{menu_list, settings_menu, Menu, MenuItemContent, FLIGHT_MENU, ROOT},
        Overlay1Display,
    },
    CoreController, CoreModel, Editable,
};

#[derive(Clone, Copy)]
pub struct MenuControl {
    pub pos: [usize; 5],
    pub return_idx: usize,
    pub menu: &'static Menu,
}

impl Default for MenuControl {
    fn default() -> Self {
        Self::new()
    }
}

impl MenuControl {
    pub fn new() -> Self {
        MenuControl {
            pos: [0; 5],
            return_idx: 0,
            menu: &FLIGHT_MENU,
        }
    }
}

pub fn key_action(key_event: &mut KeyEvent, cm: &mut CoreModel, cc: &mut CoreController) {
    fn menu_action(cm: &mut CoreModel, cc: &mut CoreController, level: usize, pos: usize) {
        // get next menu and level
        let menu_item = cm.control.menu_control.menu.items[pos];
        let next_menu = menu_list(cm, menu_item.next_menu_idx);

        // set menu pos to 0, if next level is higher than current
        if next_menu.level > level {
            cm.control.menu_control.pos[next_menu.level] = 0;
        }

        // activate next_menu
        cm.control.menu_control.menu = next_menu;
        if next_menu == &ROOT {
            close_menu_display(cm, cc);
        }

        // open editor if menu item contains something to edit
        if let MenuItemContent::EditItem(editable) = menu_item.content {
            if editable != Editable::Return {
                editor::activate_editable(editable, cm, cc);
            }
        }
    }

    if let Overlay1Display::Menu(_) = cm.config.overlay1_display {
        cc.scheduler
            .after(crate::Timer::CloseMenu, MENU_TIMEOUT.secs());
        let level = cm.control.menu_control.menu.level;
        match key_event {
            KeyEvent::Rotary1Left | KeyEvent::Rotary2Left => {
                if cm.control.menu_control.pos[level] > 0 {
                    cm.control.menu_control.pos[level] -= 1;
                }
                *key_event = KeyEvent::NoEvent
            }
            KeyEvent::Rotary1Right | KeyEvent::Rotary2Right => {
                if (cm.control.menu_control.pos[level] + 1)
                    < cm.control.menu_control.menu.items.len()
                {
                    cm.control.menu_control.pos[level] += 1;
                }
                *key_event = KeyEvent::NoEvent
            }
            KeyEvent::BtnEnc => {
                let pos = cm.control.menu_control.pos[level];
                menu_action(cm, cc, level, pos);
            }
            KeyEvent::BtnEsc => {
                let pos = cm.control.menu_control.menu.items.len() - 1;
                menu_action(cm, cc, level, pos);
            }
            KeyEvent::BtnEncS3 => close_menu_display(cm, cc),
            _ => (),
        };
    } else {
        match key_event {
            KeyEvent::BtnEnc => {
                activate_menu(&FLIGHT_MENU, cm, cc);
                *key_event = KeyEvent::NoEvent;
            }
            KeyEvent::BtnEncS3 => {
                let settings_menu = settings_menu(cm);
                activate_menu(settings_menu, cm, cc);
                *key_event = KeyEvent::NoEvent;
            }
            _ => (),
        };
    }
}

pub fn activate_menu(menu: &'static Menu, cm: &mut CoreModel, cc: &mut CoreController) {
    cm.control.menu_control.pos[menu.level] = 0;
    cm.control.menu_control.menu = menu;

    let mode = if menu == &FLIGHT_MENU {
        cm.device_const.misc.overlay_mode
    } else {
        OverlayMode::Fullscreen
    };
    cm.config.overlay1_display = Overlay1Display::Menu(mode);

    cc.scheduler
        .after(crate::Timer::CloseMenu, MENU_TIMEOUT.secs());
}

pub fn close_menu_display(cm: &mut CoreModel, cc: &mut CoreController) {
    cm.config.overlay1_display = Overlay1Display::None;
    cm.control.menu_control.menu = &ROOT;
    let _ = cc.scheduler.stop(Timer::CloseMenu, false);
}
