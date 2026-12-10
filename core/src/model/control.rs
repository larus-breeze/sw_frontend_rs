use crate::{
    controller::{CanActive, DeviceInfoControl, Editor},
    system_of_units::{FloatToLength, FloatToSpeed, Length, Speed},
    CoreModel, MenuControl, PinState, Rotation, VisibleIconData,
};
use num_enum::FromPrimitive;

/// Flymode display variants
///
/// Flymode::Climbing is displayed while circling upwind. In addition to vario signal and wind,
/// the average climb is also displayed.
///
/// In Flymode::Gliding the mean climb is hidden and the speed command is displayed
/// graphically and as a number. Flymode::Transition is treatet like Flymode::Gliding
#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum FlyMode {
    Circling,
    StraightFlight,
}

#[derive(Clone, Copy, PartialEq)]
pub enum CirclingDirection {
    Left,
    Right,
}

impl CirclingDirection {
    pub fn from_turn_rate(turn_rate_rad_s: f32, current: Self) -> Self {
        const MIN_TURN_RATE_RAD_S: f32 = 0.03;

        if turn_rate_rad_s > MIN_TURN_RATE_RAD_S {
            Self::Left
        } else if turn_rate_rad_s < -MIN_TURN_RATE_RAD_S {
            Self::Right
        } else {
            current
        }
    }
}

/// This enum is relevant for the View component. During Vario mode, information needed to
/// optimize climbing in thermals is displayed. SppedToFly, on the other hand, is intended
/// for optimal pre-flight.
#[repr(u8)]
#[derive(PartialEq, Clone, Copy)]
pub enum VarioMode {
    Vario,
    SpeedToFly,
}

impl From<u8> for VarioMode {
    fn from(value: u8) -> Self {
        if value == 1 {
            VarioMode::SpeedToFly
        } else {
            VarioMode::Vario
        }
    }
}

impl core::ops::Not for VarioMode {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            VarioMode::Vario => VarioMode::SpeedToFly,
            VarioMode::SpeedToFly => VarioMode::Vario,
        }
    }
}

/// This determines how to switch between the two modes of VarioMode Vario and SpeedToFly:
/// automatic, manual Vario or manual SpeedToFly.
#[repr(u8)]
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum VarioModeControl {
    Auto,
    InputPin,
    Nmea,
    Can,
}

pub const VARIO_MODE_CONTROL_AUTO: &str = "Auto";
pub const VARIO_MODE_CONTROL_PIN: &str = "Input Pin";
pub const VARIO_MODE_CONTROL_NMEA: &str = "NMEA";
pub const VARIO_MODE_CONTROL_CAN: &str = "CAN";

impl From<u8> for VarioModeControl {
    fn from(value: u8) -> Self {
        match value {
            1 => VarioModeControl::InputPin,
            2 => VarioModeControl::Nmea,
            3 => VarioModeControl::Can,
            _ => VarioModeControl::Auto,
        }
    }
}

impl From<&str> for VarioModeControl {
    fn from(value: &str) -> Self {
        match value {
            VARIO_MODE_CONTROL_NMEA => VarioModeControl::Nmea,
            VARIO_MODE_CONTROL_PIN => VarioModeControl::InputPin,
            VARIO_MODE_CONTROL_CAN => VarioModeControl::Can,
            _ => VarioModeControl::Auto,
        }
    }
}

impl VarioModeControl {
    pub fn as_str(&self) -> &'static str {
        match self {
            VarioModeControl::Auto => VARIO_MODE_CONTROL_AUTO,
            VarioModeControl::InputPin => VARIO_MODE_CONTROL_PIN,
            VarioModeControl::Nmea => VARIO_MODE_CONTROL_NMEA,
            VarioModeControl::Can => VARIO_MODE_CONTROL_CAN,
        }
    }
}

#[derive(Clone, Copy, PartialEq, FromPrimitive, Debug)]
#[repr(u8)]
pub enum VarioNettoMode {
    #[default]
    Vario,
    Netto,
    NettoPlus,
}

#[allow(unused)]
pub const VARIO_NETTO_MODE_VARIO: &str = "Vario";
pub const VARIO_NETTO_MODE_NETTO: &str = "Netto";
pub const VARIO_NETTO_MODE_NETTO_PLUS: &str = "Netto Plus";

impl From<&str> for VarioNettoMode {
    fn from(value: &str) -> Self {
        match value {
            VARIO_NETTO_MODE_NETTO => VarioNettoMode::Netto,
            VARIO_NETTO_MODE_NETTO_PLUS => VarioNettoMode::NettoPlus,
            _ => VarioNettoMode::Vario,
        }
    }
}

#[repr(u8)]
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum DataSource {
    Frontend,
    Sensorbox,
}

pub const DATA_SOURCE_FRONTEND: &str = "Frontend";
pub const DATA_SOURCE_SENSORBOX: &str = "Sensorbox";

impl From<u8> for DataSource {
    fn from(value: u8) -> Self {
        match value {
            1 => DataSource::Sensorbox,
            _ => DataSource::Frontend,
        }
    }
}

impl From<&str> for DataSource {
    fn from(value: &str) -> Self {
        match value {
            DATA_SOURCE_SENSORBOX => DataSource::Sensorbox,
            _ => DataSource::Frontend,
        }
    }
}

impl DataSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            DataSource::Frontend => DATA_SOURCE_FRONTEND,
            DataSource::Sensorbox => DATA_SOURCE_SENSORBOX,
        }
    }
}

/// Enum for calculation of thermal climb rate
#[derive(Clone, Copy, PartialEq)]
pub enum TcrMode {
    StraightFlight,
    Transition,
    Climbing,
}

/// Enum for Larus System State
#[derive(Clone, Copy, PartialEq)]
pub enum SystemState {
    NoCom,
    CanOk,
    CanAndGpsOk,
}

/// Struct to store pin states
#[derive(Clone, Copy)]
pub struct HwPins {
    pub in_breakes: PinState,
    pub in_drain: PinState,
    pub in_gear: PinState,
    pub in_speed_to_fly: PinState,
    pub out_flash: PinState,
}

impl Default for HwPins {
    fn default() -> Self {
        // Input Pins are set by hardware, simulator sets them to High
        // Output pins are set during initialization to low
        HwPins {
            in_breakes: PinState::High,
            in_drain: PinState::High,
            in_gear: PinState::High,
            in_speed_to_fly: PinState::High,
            out_flash: PinState::Low,
        }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq)]
pub enum VisibleIcon {
    NoIcon = 0b0000_0000,
    Simulate = 0b0000_0001,
    GearAlarm = 0b0000_0010,
    Attention = 0b0000_0100,
}

impl From<u8> for VisibleIcon {
    fn from(input: u8) -> Self {
        match input {
            0b0000_0001 => VisibleIcon::Simulate,
            0b0000_0010 => VisibleIcon::GearAlarm,
            0b0000_0100 => VisibleIcon::Attention,
            _ => VisibleIcon::NoIcon,
        }
    }
}

impl VisibleIcon {
    pub fn icon_data(&self, cm: &CoreModel) -> Option<&'static VisibleIconData> {
        match self {
            VisibleIcon::NoIcon => None,
            VisibleIcon::Simulate => Some(&cm.device_const.sizes.vario.icons[0]),
            VisibleIcon::GearAlarm => Some(&cm.device_const.sizes.vario.icons[1]),
            VisibleIcon::Attention => Some(&cm.device_const.sizes.vario.icons[2]),
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct VisibleIcons(u8);

impl VisibleIcons {
    pub fn show(&mut self, icon: VisibleIcon) {
        self.0 |= icon as u8;
    }

    pub fn hide(&mut self, icon: VisibleIcon) {
        self.0 &= !(icon as u8);
    }
    pub fn iter(&self) -> impl Iterator<Item = VisibleIcon> {
        let mut bits = self.0;

        core::iter::from_fn(move || {
            if bits == 0 {
                return None;
            }

            let bit = bits.isolate_lowest_one();
            bits &= bits - 1;

            Some(VisibleIcon::from(bit))
        })
    }
}

/// Metastructure for different control variables
#[derive(Clone, Copy)]
pub struct Control {
    /// Count ticks the firmware is alive (100ms)
    pub alive_ticks: u32,
    /// Count ticks average climb rates slave mode is active (1s)
    pub avg_climb_slave_ticks: u16,
    /// State of the Larus system
    pub system_state: SystemState,
    /// Bit pattern of all can bus devices
    pub can_devices: u32,
    /// FlyMode::Circling, FlyMode::StraightFlight
    pub fly_mode: FlyMode,
    /// Last detected circling direction
    pub circling_direction: CirclingDirection,
    /// VarioMode::Vario, VarioMode::SpeedToFly
    pub vario_mode: VarioMode,
    /// VarioMode::Vario, VarioMode::SpeedToFly, VarioMode::Auto
    pub vario_mode_control: VarioModeControl,
    /// VarioNettoMode::Vario, VarioNettoMode::Netto, VarioNettoMode::NettoPlus
    pub vario_netto_mode: VarioNettoMode,
    /// Sets the switching point Vario/SpeedToFly in relation to speed of the best l/d ratio
    pub vario_mode_switch_ratio: f32,
    /// Speed limit above which SpeedToFly is activated
    pub speed_to_fly_limit: Speed,
    /// EditMode::Section, EditMode::Fullscreen
    pub pers_ticks: u32,
    /// TcrMode::StraightFlight, TcrMode::Transition, TcrMode::Climbing
    pub tcr_mode: TcrMode,
    /// Measurement of time climbing
    pub tcr_1s_climb_ticks: u32,
    /// Measurement of time transient climb <-> straigt flight
    pub tcr_1s_transient_ticks: u32,
    /// Height at the beginning of the climb
    pub tcr_start: Length,
    /// General Editor
    pub editor: Editor,
    /// Menu Control
    pub menu_control: MenuControl,
    /// Screen Rotation
    pub rotation: Rotation,
    /// Reset Config
    pub reset_config: i8,
    /// Volume for alarms
    pub alarm_volume: i8,
    /// Source average climb rate
    pub avg_climb_rate_src: DataSource,
    /// Energy arrow multiplying factor
    pub energy_arrow_mult: f32,
    /// Information about CAN Master (uses device can base address or not)
    pub is_can_master: bool,
    /// Data for Device Info Control
    pub device_info_control: DeviceInfoControl,
    /// Store pin states of input and output pins
    pub hw_pins: HwPins,
    /// Visible icons are shown on display in mode vario
    pub vislible_icons: VisibleIcons,
}

impl Default for Control {
    fn default() -> Self {
        Self {
            alive_ticks: 0,
            avg_climb_slave_ticks: 0,
            system_state: SystemState::NoCom,
            can_devices: CanActive::None as u32,
            fly_mode: FlyMode::StraightFlight,
            circling_direction: CirclingDirection::Right,
            vario_mode: VarioMode::Vario,
            vario_mode_control: VarioModeControl::Auto,
            vario_netto_mode: VarioNettoMode::Vario,
            vario_mode_switch_ratio: 1.10,
            speed_to_fly_limit: 105.0.km_h(),
            pers_ticks: 0,
            tcr_mode: TcrMode::StraightFlight,
            tcr_1s_climb_ticks: 0,
            tcr_1s_transient_ticks: 0,
            tcr_start: 0.0.m(),
            editor: Editor::new(),
            menu_control: MenuControl::new(),
            rotation: Rotation::Rotate0,
            reset_config: 0,
            alarm_volume: 15,
            avg_climb_rate_src: DataSource::Frontend,
            energy_arrow_mult: 0.0,
            is_can_master: false,
            device_info_control: DeviceInfoControl::default(),
            hw_pins: HwPins::default(),
            vislible_icons: VisibleIcons::default(),
        }
    }
}
