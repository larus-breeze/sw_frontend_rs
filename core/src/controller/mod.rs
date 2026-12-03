mod helpers;
pub use helpers::{
    can_frame::*,
    can_ids::{audio_legacy, frontend_legacy, sensor_legacy, GenericId, SpecialId},
    CanActive, CanConfigId, CircleStats, IntToDuration, NmeaBuffer, RemoteConfig, Scheduler, Tim,
};
pub(crate) use helpers::{
    DrainControl, FlashControl, GearAlarmControl, GearPins, InPinFunction, InTogglePinFunction,
    OutPinFunction, SpeedToFlyControl, ONE_PIN_MODE, PIN_IN_CLOSE, PIN_IN_OPEN, PIN_IN_TOGGLE,
    PIN_NONE, PIN_OUT_CLOSE, PIN_OUT_OPEN, TWO_PIN_MODE,
};

mod device_info;
pub use device_info::DeviceInfoControl;

mod editor;
pub use editor::{close_edit_frame, Editor};

mod menu;
pub use menu::{close_menu_display, MenuControl};

mod fw_update;
use fw_update::FwUpdateController;

mod sound;
pub use sound::{
    get_snd_spreading_factor, set_snd_spreading_factor, SoundControl, SoundParams, Waveform,
    SND_EXP_MUL, WAVEFORM_RECTANGULAR, WAVEFORM_SAWTOOTH, WAVEFORM_SINE_WAVE, WAVEFORM_TRIANGULAR,
};

mod tick_1s;
use tick_1s::*;

pub mod persist;
pub use persist::{profile_always_0, store_persistence_ids, Echo, PersistenceId};

use crate::{
    basic_config::{CONTROLLER_TICK_RATE, MAX_TX_FRAMES},
    common::PTxFrames,
    flight_physics::Polar,
    model::{CirclingDirection, DataSource, DisplayActive, EditMode, VarioModeControl},
    system_of_units::{FloatToSpeed, Speed},
    utils::{KeyEvent, PIdleEvents, Pt1},
    CPersistenceItems, CoreModel, DeviceEvent, Editable, Event, IdleEvent, InputPinState,
    PersistenceItem, SdCardCmd, VarioMode,
};
use helpers::nmea_cyclic_200ms;

#[allow(unused_imports)]
use micromath::F32Ext;

use heapless::{FnvIndexMap, FnvIndexSet};

pub enum Direction {
    Forward,
    Backward,
}

pub enum ControlResult {
    Nothing,
    Edit(EditMode, Editable),
    NextDisplay(Direction),
}

pub type Callback = fn(cm: &mut CoreModel, cc: &mut CoreController);

pub enum Timer {
    Ticker1Hz,
    NmeaFast,
    PersistSetting,
    CloseEditFrame,
    CloseMenu,
}

pub const MAX_PERS_IDS: usize = 8;

pub struct CoreController {
    pub polar: Polar,
    pub drain_control: DrainControl,
    pub flash_control: FlashControl,
    pub speed_to_fly_control: SpeedToFlyControl,
    pub gear_alarm_control: GearAlarmControl,
    fw_update_control: FwUpdateController,
    sound_control: SoundControl,
    ms: u16,
    last_vario_mode: VarioMode,
    av2_climb_rate: Pt1<Speed>,
    av_speed_to_fly: Pt1<Speed>,
    circle_stats: CircleStats,
    pub nmea_buffer: NmeaBuffer,
    pub scheduler: Scheduler<5>,
    pub pers_vals: FnvIndexMap<PersistenceId, PersistenceItem, MAX_PERS_IDS>,
    pub nmea_vals: FnvIndexSet<PersistenceId, MAX_PERS_IDS>,
    pub remote_val: Option<(CanConfigId, RemoteConfig)>,
    queue_to_idle_task: PIdleEvents,
    queue_from_idle_task: CPersistenceItems,
    p_tx_frames: PTxFrames<MAX_TX_FRAMES>,
}

impl CoreController {
    pub fn new(
        core_model: &mut CoreModel,
        queue_to_idle_task: PIdleEvents,
        queue_from_idle_task: CPersistenceItems,
        p_tx_frames: PTxFrames<MAX_TX_FRAMES>,
    ) -> Self {
        let av2_climb_rate = Pt1::new(
            0.0.m_s(),
            CONTROLLER_TICK_RATE,
            core_model.config.av2_climb_rate_tc,
        );
        let av_speed_to_fly = Pt1::new(
            0.0.m_s(),
            CONTROLLER_TICK_RATE,
            core_model.config.av_speed_to_fly_tc,
        );
        let mut scheduler = Scheduler::new([
            Tim::new(recalc_polar),
            Tim::new(nmea_cyclic_200ms),
            Tim::new(store_persistence_ids),
            Tim::new(close_edit_frame),
            Tim::new(close_menu_display),
        ]);
        scheduler.every(Timer::Ticker1Hz, 1.secs());
        scheduler.every(Timer::NmeaFast, 200.millis());
        let mut polar = Polar::default();
        polar.recalc_glider(&core_model.glider_data);
        Self {
            polar,
            drain_control: DrainControl::default(),
            flash_control: FlashControl::default(),
            speed_to_fly_control: SpeedToFlyControl::default(),
            gear_alarm_control: GearAlarmControl::default(),
            sound_control: SoundControl::default(),
            ms: 0,
            last_vario_mode: VarioMode::Vario,
            fw_update_control: FwUpdateController::new(core_model),
            av2_climb_rate,
            av_speed_to_fly,
            circle_stats: CircleStats::default(),
            nmea_buffer: NmeaBuffer::new(),
            scheduler,
            nmea_vals: FnvIndexSet::new(),
            pers_vals: FnvIndexMap::new(),
            remote_val: None,
            queue_to_idle_task,
            queue_from_idle_task,
            p_tx_frames,
        }
    }

    pub fn event_handler(&mut self, event: Event, cm: &mut CoreModel) {
        match event {
            Event::KeyItem(key_event) => self.key_action(cm, key_event),
            Event::DeviceItem(device_event) => self.device_action(cm, &device_event),
            Event::InputItem(input_event) => self.input_action(cm, input_event),
        }
    }

    /// Call this latest after 1 ms
    ///
    /// time_ms is the absolute time. The internal counter is updated tick by tick until the time
    /// is caught up. A maximum of one callback routine is started in one call.
    pub fn tick_1ms(&mut self, time_ms: u16, cm: &mut CoreModel) -> bool {
        let mut recalc = false;
        while self.ms != time_ms {
            self.ms = self.ms.wrapping_add(1);
            match self.ms % 100 {
                0 => {
                    // call scheduler every 100ms
                    let _ = self.scheduler.tick_100ms();
                }
                1 => {
                    self.tick_100ms(cm); // call 100ms tick routine
                    recalc = true;
                }
                _ => {
                    // alternatively: execute a callback every ms as long as available
                    if let Some(callback) = self.scheduler.next_callback() {
                        callback(cm, self);
                    }
                }
            }
        }
        // Check queue everey time, tick_1ms is called
        if let Some(item) = self.queue_from_idle_task.dequeue() {
            // silently ignores values like NAN, is_subnormal etc
            let _ = persist::restore_item(self, cm, item);
        }
        recalc
    }

    pub fn set_ms(&mut self, time_ms: u16) {
        self.ms = time_ms;
    }

    pub fn recalc_glider(&mut self, cm: &mut CoreModel) {
        self.polar.recalc_glider(&cm.glider_data);
    }

    fn tick_100ms(&mut self, core_model: &mut CoreModel) {
        core_model.control.alive_ticks = core_model.control.alive_ticks.wrapping_add(1);
        core_model.control.circling_direction = CirclingDirection::from_turn_rate(
            core_model.sensor.turn_rate.to_rad_s(),
            core_model.control.circling_direction,
        );

        if core_model.control.vario_mode == VarioMode::Vario {
            self.av2_climb_rate.tick(core_model.sensor.climb_rate);
            if core_model.control.avg_climb_slave_ticks == 0 {
                core_model.calculated.av2_climb_rate = self.av2_climb_rate.value();
            }
        }

        // Calculate speed_to_fly and speed_to_fly_dif
        let climb_rate = core_model.sensor.climb_rate;
        let mc_cready = core_model.config.mc_cready;
        let sink_rate = self.polar.sink_rate(core_model.sensor.airspeed);
        core_model.calculated.speed_to_fly =
            self.polar.speed_to_fly(climb_rate - sink_rate, mc_cready);
        self.av_speed_to_fly
            .tick(core_model.calculated.speed_to_fly.ias());
        core_model.calculated.av_speed_to_fly = self.av_speed_to_fly.value();
        core_model.calculated.speed_to_fly_dif =
            core_model.calculated.av_speed_to_fly - core_model.sensor.airspeed.ias();

        let can_frame = core_model.can_frame_avg_climb_rates();
        let _ = self.p_tx_frames.enqueue(can_frame); // ignore when queue is full

        // calc sound params
        if let Some(event) = self.sound_control.sound(core_model) {
            self.send_idle_event(event);
        }

        // create frame for external CAN loudspeaker
        let can_frame = core_model.can_frame_sound();
        let _ = self.p_tx_frames.enqueue(can_frame); // ignore when queue is full
    }

    pub fn send_idle_event(&mut self, idle_event: IdleEvent) {
        let _ = self.queue_to_idle_task.enqueue(idle_event);
    }

    // Event handler for reactions to inputs
    fn input_action(&mut self, cm: &mut CoreModel, input_event: InputPinState) {
        match input_event {
            InputPinState::Io1(state) => self.drain_control.set_state(cm, state),
            InputPinState::Io2(state) => self.speed_to_fly_control.set_state(cm, state),
            InputPinState::Io3(state) => {
                let active = self.gear_alarm_control.set_gear_pin_state(cm, state);
                self.sound_control
                    .set_scenario(sound::SoundScenario::GearAlarm, active);
            }
            InputPinState::Io4(state) => {
                let active = self.gear_alarm_control.set_airbrakes_pin_state(cm, state);
                self.sound_control
                    .set_scenario(sound::SoundScenario::GearAlarm, active);
            }
        }
    }

    // Event handler for events generated by the device
    fn device_action(&mut self, cm: &mut CoreModel, device_event: &DeviceEvent) {
        match device_event {
            DeviceEvent::FwAvailable(_) => {
                cm.fw_update.state = *device_event;
                cm.config.last_display_active = cm.config.display_active;
                cm.config.display_active = DisplayActive::FirmwareUpdate;
                self.send_idle_event(IdleEvent::SdCardItem(SdCardCmd::SwUpdateAccepted))
            }
            DeviceEvent::UploadFailed => {
                cm.fw_update.state = *device_event;
                cm.config.last_display_active = cm.config.display_active;
                cm.config.display_active = DisplayActive::FirmwareUpdate;
            }
            DeviceEvent::UploadFinished => {
                cm.fw_update.state = *device_event;
                cm.config.display_active = cm.config.last_display_active
            }
            DeviceEvent::FlashEraseFinish(success) => {
                self.bintrans_flash_completed(cm, *success);
            }
            DeviceEvent::FlashWriteFinish(success) => {
                self.bintrans_flash_completed(cm, *success);
            }
            DeviceEvent::FlashCrcOk(success) => {
                self.bintrans_flash_completed(cm, *success);
            }
            _ => (),
        }
    }

    // Event handler for keystrokes
    fn key_action(&mut self, cm: &mut CoreModel, mut key_event: KeyEvent) {
        if cm.config.display_active == DisplayActive::FirmwareUpdate {
            if cm.fw_update.state == DeviceEvent::UploadFailed && key_event == KeyEvent::BtnEnc {
                // accept error message
                cm.fw_update.state = DeviceEvent::UploadFinished;
                cm.config.display_active = cm.config.last_display_active;
            }
            // in firmware update mode all ohter display apps are blocked
            key_event = KeyEvent::NoEvent;
        }
        editor::key_action(&mut key_event, cm, self);
        menu::key_action(&mut key_event, cm, self);
        device_info::key_action(&mut key_event, cm, self);
    }
}
