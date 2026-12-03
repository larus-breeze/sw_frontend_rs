use crate::{DateTime, PersistenceId, PersistenceItem};
use heapless::spsc::{Consumer, Producer, Queue};

#[derive(Debug, Copy, Clone)]
pub enum IdleEvent {
    SetEepromItem(PersistenceItem),
    ClearEepromItems(&'static [PersistenceId]),
    RestoreEepromItems,
    RestoreToSandardProfile,
    SdCardItem(SdCardCmd),
    FeedTheDog,
    SetGain(u8),
    DateTime(DateTime),
    ResetDevice(ResetReason),
    Output1(PinState),
    Output2(PinState),
    FlashErase(u32),                // size
    FlashWrite(u32, &'static [u8]), // offset, data
    FlashCheckCrc(u32, u32),        // size, expected_crc
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum PinState {
    Low,
    High,
}

impl core::ops::Not for PinState {
    type Output = Self;

    fn not(self) -> Self::Output {
        match self {
            PinState::High => PinState::Low,
            PinState::Low => PinState::High,
        }
    }
}

impl core::convert::From<bool> for PinState {
    fn from(is_high: bool) -> Self {
        if is_high {
            PinState::High
        } else {
            PinState::Low
        }
    }
}

impl PinState {
    pub fn as_str(&self) -> &'static str {
        match self {
            PinState::Low => "Low",
            PinState::High => "High",
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum ResetReason {
    NoReason,
    PrepareSoftwareUpdate,
    DoUpdate,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum SdCardCmd {
    SwUpdateAccepted,
    SwUpdateCanceled,
}

// This queue transports the configuration PersItems from controller to the idle loop.
const MAX_IDLE_EVENTS: usize = 20;
pub type QIdleEvents = Queue<IdleEvent, MAX_IDLE_EVENTS>;
pub type PIdleEvents = Producer<'static, IdleEvent, MAX_IDLE_EVENTS>;
pub type CIdleEvents = Consumer<'static, IdleEvent, MAX_IDLE_EVENTS>;
