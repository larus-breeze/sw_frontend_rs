use super::{Content, EditableFuncs, EnumParams, F32Params, ListParams, Params};
use crate::{
    controller::{
        Waveform, WAVEFORM_RECTANGULAR, WAVEFORM_SAWTOOTH, WAVEFORM_SINE_WAVE, WAVEFORM_TRIANGULAR,
    },
    get_snd_spreading_factor, menu,
    model::{
        config::{
            UnitHeight, UnitHorizontalSpeed, UnitVerticalSpeed, ALWAYS_CONTINOUS, CONT_LOWER_MC,
            CONT_NOT_CONTINUOUS, DEVICE_INFO, HORIZON, UNIT_FEET, UNIT_FPM, UNIT_KMPH, UNIT_KNOTS,
            UNIT_METER, UNIT_MPH, UNIT_MPS, VARIO,
        },
        control::{
            DATA_SOURCE_FRONTEND, DATA_SOURCE_SENSORBOX, VARIO_NETTO_MODE_NETTO,
            VARIO_NETTO_MODE_NETTO_PLUS, VARIO_NETTO_MODE_VARIO,
        },
        DataSource, DisplayActive, DisplayTheme, VarioNettoMode,
    },
    persist::{self, persist_set},
    polar_store,
    utils::{TString, Variant},
    view::viewable::{
        centerview::{CenterType, CenterView},
        vario_infoview::{Info3View, LineView, Placement},
    },
    CoreController, CoreModel, Echo, PersistenceId, StfSoundMode,
};
use tfmt::Convert;

pub struct AlarmVolume;
const VOLUME_PARAMS: Params = Params::F32(F32Params {
    min: 0.0,
    max: 50.0,
    small_inc: 1.0,
    big_inc: 3.0,
    dec_places: 0,
    unit: "",
});

impl EditableFuncs for AlarmVolume {
    fn name() -> &'static str {
        "Alarm Volume"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.control.alarm_volume as f32))
    }

    fn params(_cm: &CoreModel) -> Params {
        VOLUME_PARAMS
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::I8(val as i8),
                PersistenceId::AlarmVolume,
                Echo::None,
            );
        }
    }
}

pub struct AvgClimbRateSrc;
impl EditableFuncs for AvgClimbRateSrc {
    fn name() -> &'static str {
        "Avg Climb Source"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::Enum(TString::<16>::from_str(
            cm.control.avg_climb_rate_src.as_str(),
        ))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [DATA_SOURCE_FRONTEND, DATA_SOURCE_SENSORBOX, "", "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let source = DataSource::from(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::U32(source as u32),
                PersistenceId::AvgClimbeRateSrc,
                Echo::None,
            );
        }
    }
}

pub struct BatteryGood;
const BAT_PARAMS: Params = Params::F32(F32Params {
    min: 7.0,
    max: 15.0,
    small_inc: 0.1,
    big_inc: 1.0,
    dec_places: 1,
    unit: "V",
});

impl EditableFuncs for BatteryGood {
    fn name() -> &'static str {
        "Battery Good"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.battery_good))
    }

    fn params(_cm: &CoreModel) -> Params {
        BAT_PARAMS
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(val),
                PersistenceId::BatteryGood,
                Echo::None,
            );
        }
    }
}

pub struct BatteryLow;
impl EditableFuncs for BatteryLow {
    fn name() -> &'static str {
        "Battery Low"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.battery_low))
    }

    fn params(_cm: &CoreModel) -> Params {
        BAT_PARAMS
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(val),
                PersistenceId::BatteryLow,
                Echo::None,
            );
        }
    }
}

pub struct CenterFrequency;
impl EditableFuncs for CenterFrequency {
    fn name() -> &'static str {
        "Center Frequency"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.snd_center_freq))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 500.0,
            max: 1000.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit: "Hz",
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(val),
                PersistenceId::CenterFrequency,
                Echo::Can,
            );
        }
    }
}

pub struct CenterViewCircling;
impl EditableFuncs for CenterViewCircling {
    fn name() -> &'static str {
        "Center Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(
            cm.config
                .center_circling
                .sorted_as_i32(CenterType::Circling),
        )
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(CenterView::from_sorted(idx as usize, CenterType::Circling).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: CenterView::max(CenterType::Circling) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = CenterView::from_sorted(value as usize, CenterType::Circling) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::CenterViewCircling,
                Echo::None,
            )
        }
    }
}

pub struct CenterViewStraight;
impl EditableFuncs for CenterViewStraight {
    fn name() -> &'static str {
        "Center Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(
            cm.config
                .center_straight
                .sorted_as_i32(CenterType::Straight),
        )
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(CenterView::from_sorted(idx as usize, CenterType::Straight).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: CenterView::max(CenterType::Straight) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = CenterView::from_sorted(value as usize, CenterType::Straight) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::CenterViewStraight,
                Echo::None,
            )
        }
    }
}

pub struct Display;

impl EditableFuncs for Display {
    fn name() -> &'static str {
        "Display"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.config.last_display_active {
            DisplayActive::Horizon => Content::Enum(TString::<16>::from_str(HORIZON)),
            DisplayActive::DeviceInfo => Content::Enum(TString::<16>::from_str(DEVICE_INFO)),
            _ => Content::Enum(TString::<16>::from_str(VARIO)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [VARIO, HORIZON, DEVICE_INFO, "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let display_active = DisplayActive::from(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::U32(display_active as u32),
                PersistenceId::Display,
                Echo::None,
            );
        }
    }
}

pub struct Glider;
impl EditableFuncs for Glider {
    fn name() -> &'static str {
        "Glider"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let sorted_idx = polar_store::to_sorted_idx(cm.config.glider_idx as usize);
        Content::List(sorted_idx as i32)
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        let raw_idx = polar_store::to_raw_idx(idx as usize);
        let name = polar_store::from_raw_idx(raw_idx).name;
        convert.write_str(name).unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: polar_store::size() as i32 - 1,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(sorted_idx) = content {
            let raw_idx = polar_store::to_raw_idx(sorted_idx as usize) as u32;
            persist::persist_set(
                cc,
                cm,
                Variant::U32(raw_idx),
                PersistenceId::Glider,
                Echo::None,
            )
        }
    }
}

pub struct GliderSymbol;
const ON: &str = "On";
const OFF: &str = "Off";

impl EditableFuncs for GliderSymbol {
    fn name() -> &'static str {
        "Glider Symbol"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        if cm.config.glider_symbol {
            Content::Enum(TString::<16>::from_str(ON))
        } else {
            Content::Enum(TString::<16>::from_str(OFF))
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [ON, OFF, "", "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Bool(val.as_str() == ON),
                PersistenceId::GliderSymbol,
                Echo::None,
            );
        }
    }
}

pub struct Info1Vario;
impl EditableFuncs for Info1Vario {
    fn name() -> &'static str {
        "Info 1 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info1_vario.sorted_as_i32(Placement::Top))
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(LineView::from_sorted(idx as usize, Placement::Top).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: LineView::max(Placement::Top) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = LineView::from_sorted(value as usize, Placement::Top) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::Info1Vario,
                Echo::None,
            )
        }
    }
}

pub struct Info1Stf;
impl EditableFuncs for Info1Stf {
    fn name() -> &'static str {
        "Info 1 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info1_stf.sorted_as_i32(Placement::Top))
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(LineView::from_sorted(idx as usize, Placement::Top).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: LineView::max(Placement::Top) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = LineView::from_sorted(value as usize, Placement::Top) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::Info1Stf,
                Echo::None,
            )
        }
    }
}

pub struct Info2Vario;
impl EditableFuncs for Info2Vario {
    fn name() -> &'static str {
        "Info 2 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info2_vario.sorted_as_i32(Placement::Bottom))
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(LineView::from_sorted(idx as usize, Placement::Bottom).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: LineView::max(Placement::Bottom) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = LineView::from_sorted(value as usize, Placement::Bottom) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::Info2Vario,
                Echo::None,
            )
        }
    }
}

pub struct Info2Stf;
impl EditableFuncs for Info2Stf {
    fn name() -> &'static str {
        "Info 2 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info2_stf.sorted_as_i32(Placement::Bottom))
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(LineView::from_sorted(idx as usize, Placement::Bottom).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: LineView::max(Placement::Bottom) as i32,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            let variant = LineView::from_sorted(value as usize, Placement::Bottom) as i32;
            persist::persist_set(
                cc,
                cm,
                Variant::I32(variant),
                PersistenceId::Info2Stf,
                Echo::None,
            )
        }
    }
}

pub struct Info3Vario;
impl EditableFuncs for Info3Vario {
    fn name() -> &'static str {
        "Info 3 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info3_vario as i32)
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(Info3View::from(idx as u8).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: Info3View::max(),
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::I32(value),
                PersistenceId::Info3Vario,
                Echo::None,
            )
        }
    }
}

pub struct Info3Stf;
impl EditableFuncs for Info3Stf {
    fn name() -> &'static str {
        "Info 3 Content"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::List(cm.config.info3_stf as i32)
    }

    fn content_as_str(convert: &mut Convert<20>, idx: i32) {
        convert
            .write_str(Info3View::from(idx as u8).name())
            .unwrap()
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::List(ListParams {
            max: Info3View::max(),
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::List(value) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::I32(value),
                PersistenceId::Info3Stf,
                Echo::None,
            )
        }
    }
}

pub struct McCready;
impl EditableFuncs for McCready {
    fn name() -> &'static str {
        "Mac Cready"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = cm.config.unit_vertical_speed.as_f32(cm.config.mc_cready);
        Content::F32(Some(value))
    }

    fn params(cm: &CoreModel) -> Params {
        let unit = cm.config.unit_vertical_speed.as_str();
        match cm.config.unit_vertical_speed {
            UnitVerticalSpeed::Fpm => Params::F32(F32Params {
                min: 0.0,
                max: 1000.0,
                small_inc: 20.0,
                big_inc: 20.0,
                dec_places: 0,
                unit,
            }),
            UnitVerticalSpeed::Knots => Params::F32(F32Params {
                min: 0.0,
                max: 10.0,
                small_inc: 0.2,
                big_inc: 0.2,
                dec_places: 1,
                unit,
            }),
            UnitVerticalSpeed::Mps => Params::F32(F32Params {
                min: 0.0,
                max: 5.0,
                small_inc: 0.1,
                big_inc: 0.1,
                dec_places: 1,
                unit,
            }),
        }
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Speed(cm.config.unit_vertical_speed.as_speed(value)),
                PersistenceId::McCready,
                Echo::NmeaAndCan,
            );
        }
    }
}

pub struct SoundSpreading;
impl EditableFuncs for SoundSpreading {
    fn name() -> &'static str {
        "Spreading Factor"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = get_snd_spreading_factor(cm);
        Content::F32(Some(value))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 0.5,
            max: 2.0,
            small_inc: 0.1,
            big_inc: 0.2,
            dec_places: 1,
            unit: "",
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(value),
                PersistenceId::SoundSpreading,
                Echo::None,
            );
        }
    }
}

pub struct StfUpperLimit;
impl EditableFuncs for StfUpperLimit {
    fn name() -> &'static str {
        "StF Upper Limit"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = cm
            .config
            .unit_horizontal_speed
            .as_f32(cm.config.stf_upper_limit);
        Content::F32(Some(value))
    }

    fn params(cm: &CoreModel) -> Params {
        let unit = cm.config.unit_horizontal_speed.as_str();
        Params::F32(F32Params {
            min: 0.0,
            max: 50.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Speed(cm.config.unit_horizontal_speed.as_speed(value)),
                PersistenceId::StfUpperLimit,
                Echo::None,
            )
        }
    }
}

pub struct StfLowerLimit;
impl EditableFuncs for StfLowerLimit {
    fn name() -> &'static str {
        "StF Lower Limit"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = cm
            .config
            .unit_horizontal_speed
            .as_f32(cm.config.stf_lower_limit);
        Content::F32(Some(value))
    }

    fn params(cm: &CoreModel) -> Params {
        let unit = cm.config.unit_horizontal_speed.as_str();
        Params::F32(F32Params {
            min: -50.0,
            max: 0.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit,
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Speed(cm.config.unit_horizontal_speed.as_speed(value)),
                PersistenceId::StfLowerLimit,
                Echo::None,
            )
        }
    }
}

pub struct StfSoundMode_;

impl EditableFuncs for StfSoundMode_ {
    fn name() -> &'static str {
        "Stf Sound Mode"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.config.snd_stf_mode {
            StfSoundMode::ContNotContinuous => {
                Content::Enum(TString::<16>::from_str(CONT_NOT_CONTINUOUS))
            }
            StfSoundMode::Continuous => Content::Enum(TString::<16>::from_str(ALWAYS_CONTINOUS)),
            StfSoundMode::ContinuousLowerMc => {
                Content::Enum(TString::<16>::from_str(CONT_LOWER_MC))
            }
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [CONT_NOT_CONTINUOUS, ALWAYS_CONTINOUS, CONT_LOWER_MC, "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let stf_sound_mode = StfSoundMode::from(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::U8(stf_sound_mode as u8),
                PersistenceId::SoundStfMode,
                Echo::None,
            );
        }
    }
}

pub struct TcCircleHysteresis;
impl EditableFuncs for TcCircleHysteresis {
    fn name() -> &'static str {
        "TC Circle Hyst"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.circle_hysteresis_tc as f32))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 3.0,
            max: 30.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit: "s",
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::I8(val as i8),
                PersistenceId::TcCircleHysteresis,
                Echo::None,
            )
        }
    }
}

pub struct TcClimbRate;
impl EditableFuncs for TcClimbRate {
    fn name() -> &'static str {
        "TC Climb Rate"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.av2_climb_rate_tc))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 15.0,
            max: 120.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit: "s",
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(val),
                PersistenceId::TcClimbRate,
                Echo::Can,
            )
        }
    }
}

pub struct TcSpeedToFly;
impl EditableFuncs for TcSpeedToFly {
    fn name() -> &'static str {
        "TC Speed to Fly"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.av_speed_to_fly_tc))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 1.0,
            max: 60.0,
            small_inc: 1.0,
            big_inc: 10.0,
            dec_places: 0,
            unit: "s",
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::F32(val),
                PersistenceId::TcSpeedToFly,
                Echo::Can,
            )
        }
    }
}

pub struct Theme;
const DARK: &str = "Dark";
const BRIGHT: &str = "Bright";

impl EditableFuncs for Theme {
    fn name() -> &'static str {
        "Theme"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        if cm.config.theme == &cm.device_const.dark_theme {
            Content::Enum(TString::<16>::from_str(DARK))
        } else {
            Content::Enum(TString::<16>::from_str(BRIGHT))
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [DARK, BRIGHT, "", "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let theme = match val.as_str() {
                BRIGHT => DisplayTheme::Bright,
                _ => DisplayTheme::Dark,
            };
            persist::persist_set(
                cc,
                cm,
                Variant::U32(theme as u32),
                PersistenceId::DisplayTheme,
                Echo::None,
            );
        }
    }
}

pub struct VarioUpperLimit;
impl EditableFuncs for VarioUpperLimit {
    fn name() -> &'static str {
        "Vario Upper Limit"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = cm
            .config
            .unit_vertical_speed
            .as_f32(cm.config.vario_upper_limit);
        Content::F32(Some(value))
    }

    fn params(cm: &CoreModel) -> Params {
        let unit = cm.config.unit_vertical_speed.as_str();
        match cm.config.unit_vertical_speed {
            UnitVerticalSpeed::Fpm => Params::F32(F32Params {
                min: -2000.0,
                max: 2000.0,
                small_inc: 20.0,
                big_inc: 200.0,
                dec_places: 0,
                unit,
            }),
            UnitVerticalSpeed::Knots => Params::F32(F32Params {
                min: -20.0,
                max: 20.0,
                small_inc: 0.2,
                big_inc: 2.0,
                dec_places: 1,
                unit,
            }),
            UnitVerticalSpeed::Mps => Params::F32(F32Params {
                min: -10.0,
                max: 10.0,
                small_inc: 0.1,
                big_inc: 1.0,
                dec_places: 1,
                unit,
            }),
        }
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Speed(cm.config.unit_vertical_speed.as_speed(value)),
                PersistenceId::VarioUpperLimit,
                Echo::None,
            )
        }
    }
}

pub struct VarioLowerLimit;
impl EditableFuncs for VarioLowerLimit {
    fn name() -> &'static str {
        "Vario Lower Limit"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        let value = cm
            .config
            .unit_vertical_speed
            .as_f32(cm.config.vario_lower_limit);
        Content::F32(Some(value))
    }

    fn params(cm: &CoreModel) -> Params {
        let unit = cm.config.unit_vertical_speed.as_str();
        match cm.config.unit_vertical_speed {
            UnitVerticalSpeed::Fpm => Params::F32(F32Params {
                min: -2000.0,
                max: 2000.0,
                small_inc: 20.0,
                big_inc: 200.0,
                dec_places: 0,
                unit,
            }),
            UnitVerticalSpeed::Knots => Params::F32(F32Params {
                min: -20.0,
                max: 20.0,
                small_inc: 0.2,
                big_inc: 2.0,
                dec_places: 1,
                unit,
            }),
            UnitVerticalSpeed::Mps => Params::F32(F32Params {
                min: -10.0,
                max: 10.0,
                small_inc: 0.1,
                big_inc: 1.0,
                dec_places: 1,
                unit,
            }),
        }
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(value)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::Speed(cm.config.unit_vertical_speed.as_speed(value)),
                PersistenceId::VarioLowerLimit,
                Echo::None,
            )
        }
    }
}

pub struct VarioNettoMode_;

impl EditableFuncs for VarioNettoMode_ {
    fn name() -> &'static str {
        "Vario Mode"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.control.vario_netto_mode {
            VarioNettoMode::Netto => Content::Enum(TString::<16>::from_str(VARIO_NETTO_MODE_NETTO)),
            VarioNettoMode::NettoPlus => {
                Content::Enum(TString::<16>::from_str(VARIO_NETTO_MODE_NETTO_PLUS))
            }
            VarioNettoMode::Vario => Content::Enum(TString::<16>::from_str(VARIO_NETTO_MODE_VARIO)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [
                VARIO_NETTO_MODE_VARIO,
                VARIO_NETTO_MODE_NETTO,
                VARIO_NETTO_MODE_NETTO_PLUS,
                "",
                "",
            ],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let vario_netto_mode = VarioNettoMode::from(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::U8(vario_netto_mode as u8),
                PersistenceId::VarioNettoMode,
                Echo::None,
            );
        }
    }
}

pub struct UnitHeigth_;

impl EditableFuncs for UnitHeigth_ {
    fn name() -> &'static str {
        "Height"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.config.unit_height {
            UnitHeight::Feet => Content::Enum(TString::<16>::from_str(UNIT_FEET)),
            _ => Content::Enum(TString::<16>::from_str(UNIT_METER)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [UNIT_METER, UNIT_FEET, "", "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let unit = UnitHeight::from_str(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::I32(unit as i32),
                PersistenceId::UnitHeight,
                Echo::None,
            );
        }
    }
}

pub struct UnitHorizontalSpeed_;

impl EditableFuncs for UnitHorizontalSpeed_ {
    fn name() -> &'static str {
        "Horizontal Speed"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.config.unit_horizontal_speed {
            UnitHorizontalSpeed::Mph => Content::Enum(TString::<16>::from_str(UNIT_MPH)),
            UnitHorizontalSpeed::Knots => Content::Enum(TString::<16>::from_str(UNIT_KNOTS)),
            _ => Content::Enum(TString::<16>::from_str(UNIT_KMPH)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [UNIT_KMPH, UNIT_MPH, UNIT_KNOTS, "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let unit = UnitHorizontalSpeed::from_str(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::I32(unit as i32),
                PersistenceId::UnitHorizontalSpeed,
                Echo::None,
            );
        }
    }
}

pub struct UnitVerticalSpeed_;

impl EditableFuncs for UnitVerticalSpeed_ {
    fn name() -> &'static str {
        "Vertical Speed"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.config.unit_vertical_speed {
            UnitVerticalSpeed::Fpm => Content::Enum(TString::<16>::from_str(UNIT_FPM)),
            UnitVerticalSpeed::Knots => Content::Enum(TString::<16>::from_str(UNIT_KNOTS)),
            _ => Content::Enum(TString::<16>::from_str(UNIT_MPS)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [UNIT_MPS, UNIT_FPM, UNIT_KNOTS, "", ""],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let unit = UnitVerticalSpeed::from_str(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::I32(unit as i32),
                PersistenceId::UnitVerticalSpeed,
                Echo::None,
            );
        }
    }
}

pub struct UsageCode;
impl EditableFuncs for UsageCode {
    fn name() -> &'static str {
        "Code"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.usage_code as f32))
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::F32(F32Params {
            min: 0.0,
            max: 9999.0,
            small_inc: 1.0,
            big_inc: 100.0,
            dec_places: 0,
            unit: "",
        })
    }

    fn set_content(cm: &mut CoreModel, _cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            cm.config.usage_code = val as u16;
        }
    }
}

pub const USAGE_MODE_CLUB: &str = "Club";
pub const USAGE_MODE_NORMAL: &str = "Normal";
pub struct UsageMode;

impl EditableFuncs for UsageMode {
    fn name() -> &'static str {
        "Usage Mode"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        if cm.config.club_mode {
            Content::Enum(TString::<16>::from_str(USAGE_MODE_CLUB))
        } else {
            Content::Enum(TString::<16>::from_str(USAGE_MODE_NORMAL))
        }
    }

    fn params(cm: &CoreModel) -> Params {
        let variants = if cm.config.usage_code == cm.device_const.misc.sw_version.lower_as_u16() {
            [USAGE_MODE_NORMAL, USAGE_MODE_CLUB, "", "", ""]
        } else {
            if cm.config.club_mode {
                [USAGE_MODE_CLUB, "", "", "", ""]
            } else {
                [USAGE_MODE_NORMAL, "", "", "", ""]
            }
        };
        Params::Enum(EnumParams { variants })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            if cm.control.editor.enter_pushed {
                let club_mode = val.as_str() == USAGE_MODE_CLUB;

                // Is it necessary to modify the menu system?
                if club_mode != cm.config.club_mode {
                    cm.config.club_mode = club_mode;
                    if club_mode {
                        // Hard intervention necessary because the menu structure is being changed.
                        cm.control.menu_control.menu = &menu::club::ADVANCED_SETTINGS;
                        cm.control.menu_control.pos[2] = 0;
                        if cm.config.user_profile == 0 {
                            cm.config.user_profile = 1;
                            persist::user_profile(cm, cc);
                        }
                    } else {
                        // Hard intervention necessary because the menu structure is being changed.
                        cm.control.menu_control.menu = &menu::full::ADVANCED_SETTINGS;
                        cm.control.menu_control.pos[2] = 0;
                    }
                }

                persist_set(
                    cc,
                    cm,
                    Variant::Bool(club_mode),
                    PersistenceId::ClubMode,
                    Echo::None,
                );
            }
        }
    }
}

pub struct Volume;
impl EditableFuncs for Volume {
    fn name() -> &'static str {
        "Volume"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        Content::F32(Some(cm.config.volume as f32))
    }

    fn params(_cm: &CoreModel) -> Params {
        VOLUME_PARAMS
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::F32(Some(val)) = content {
            persist::persist_set(
                cc,
                cm,
                Variant::I8(val as i8),
                PersistenceId::Volume,
                Echo::NmeaAndCan,
            );
        }
    }
}

pub struct Waveform_;

impl EditableFuncs for Waveform_ {
    fn name() -> &'static str {
        "Waveform"
    }

    fn content(cm: &mut CoreModel, _cc: &mut CoreController) -> Content {
        match cm.calculated.sound_params.waveform {
            Waveform::Rectangular => Content::Enum(TString::<16>::from_str(WAVEFORM_RECTANGULAR)),
            Waveform::Sawtooth => Content::Enum(TString::<16>::from_str(WAVEFORM_SAWTOOTH)),
            Waveform::SineWave => Content::Enum(TString::<16>::from_str(WAVEFORM_SINE_WAVE)),
            Waveform::Triangular => Content::Enum(TString::<16>::from_str(WAVEFORM_TRIANGULAR)),
        }
    }

    fn params(_cm: &CoreModel) -> Params {
        Params::Enum(EnumParams {
            variants: [
                WAVEFORM_RECTANGULAR,
                WAVEFORM_SAWTOOTH,
                WAVEFORM_SINE_WAVE,
                WAVEFORM_TRIANGULAR,
                "",
            ],
        })
    }

    fn set_content(cm: &mut CoreModel, cc: &mut CoreController, content: Content) {
        if let Content::Enum(val) = content {
            let waveform = Waveform::from(val.as_str());
            persist::persist_set(
                cc,
                cm,
                Variant::U8(waveform as u8),
                PersistenceId::Waveform,
                Echo::None,
            );
        }
    }
}
