use defmt::trace;

use crate::{DevController, copy_update_from_sdcard, driver::*, install_and_restart, utils::{HW_VERSION, SW_VERSION, flash_erase, flash_write, upper_flash_crc, upper_flash_has_fw_image}};
use corelib::{CIdleEvents, CoreModel, DeviceEvent, Eeprom, Event, IdleEvent, PPersistenceItems, PinState, ResetReason, SdCardCmd};
use fugit::ExtU32;
use stm32h7xx_hal::{
    gpio::{Output, Pin, PinState::High},
    device::I2C1,
    i2c::{Error as I2cError, I2c},
    independent_watchdog::IndependentWatchdog,
};

pub struct OutputPins {
    pub o1: Pin<'G', 2, Output>,
    pub o2: Pin<'K', 2, Output>,
}

impl OutputPins {
    pub fn new(o1: Pin<'G', 2>, o2: Pin<'K', 2>) -> Self {
        OutputPins {
            o1: o1.into_push_pull_output_in_state(High),
            o2: o2.into_push_pull_output_in_state(High),
        }
    }
}

pub struct IdleLoop {
    amplifier: Amplifier<I2cManager>,
    eeprom: Eeprom<Storage<I2cManager, I2cError>>,
    queue_to_idle_task: CIdleEvents,
    queue_from_idle_task: PPersistenceItems,
    q_events: &'static QEvents,
    watchdog: IndependentWatchdog,
    output_pins: OutputPins,
}

impl IdleLoop {
    pub fn new(
        output_pins: OutputPins,
        i2c: I2c<I2C1>,
        mut watchdog: IndependentWatchdog,
        queue_to_idle_task: CIdleEvents,
        queue_from_idle_task: PPersistenceItems,
        q_events: &'static QEvents,
        cm: &mut CoreModel,
        dc: &mut DevController,
    ) -> Self {
        let i2c = I2cManager::new(i2c);
        let eeprom = Storage::new(i2c).unwrap();
        let amplifier = Amplifier::new(I2cManager::clone());
        dc.core().recalc_glider(cm);

        // find a new image on sdcard and copy it to upper flash
        copy_update_from_sdcard();

        // a new image in upper flash (from sdcard or from can bus)?
        if let Some(version) = upper_flash_has_fw_image(SW_VERSION, HW_VERSION) {
            // if yes => inform application to show the software update screen
            let event = Event::DeviceItem(DeviceEvent::FwAvailable(version));
            let _ = q_events.enqueue(event);
            trace!("Update available: {}", version);
        } else  {
            if let Some(reset_watch) = ResetWatch::init() {
                if reset_watch.reset_reason() == ResetReason::DoUpdate {
                    let event = Event::DeviceItem(DeviceEvent::UploadFailed);
                    let _ = q_events.enqueue(event);
                }
            }
        }

        // Watchdog starts only in release builds
        if !cfg!(debug_assertions) {
            watchdog.start(1000.millis());
            trace!("Start watchdog");
        }

        IdleLoop {
            output_pins,
            amplifier,
            eeprom,
            queue_to_idle_task,
            queue_from_idle_task,
            q_events,
            watchdog,
        }
    }

    pub fn idle_loop(&mut self) -> ! {

        let mut restore_eeprom_items = true;
        loop {

            if restore_eeprom_items {
                // load all PersistencItems from eeprom and push the to application
                for item in self.eeprom.iter_over(corelib::EepromTopic::ConfigValues) {
                    while !self.queue_from_idle_task.ready() {
                        // wait for space in Queue
                        rtic::export::wfi()
                    }
                    let _ = self.queue_from_idle_task.enqueue(item);
                }
                restore_eeprom_items = false;
            }

            while self.queue_to_idle_task.len() > 0 {
                let idle_event = self.queue_to_idle_task.dequeue().unwrap();
                match idle_event {
                    IdleEvent::SetEepromItem(item) => {
                        trace!("Save to EEPROM '{:?}'", item.id);
                        self.eeprom.write_item(item).unwrap();
                    }
                    IdleEvent::ClearEepromItems(items_list) => {
                        self.eeprom.delete_items_list(items_list).unwrap();
                    }
                    IdleEvent::RestoreEepromItems => restore_eeprom_items = true,
                    IdleEvent::RestoreToSandardProfile => {
                        let _ = self.eeprom.restore_standard();
                    }
                    IdleEvent::FeedTheDog => self.watchdog.feed(),
                    IdleEvent::SetGain(gain) => {
                        self.amplifier.set_gain(gain);
                    }
                    IdleEvent::SdCardItem(item) => {
                        match item {
                            SdCardCmd::SwUpdateAccepted => {
                                let event = Event::DeviceItem(DeviceEvent::Installing);
                                if self.q_events.enqueue(event).is_ok() {
                                    delay_ms(200); // Give the display a chance to update
                                    trace!("Sw update is accepted -> install and restart");
                                    self.watchdog.feed();
                                    self.watchdog.start(20.secs());
                                    install_and_restart();
                                }
                            }
                            // Should never happen, Updates are always accepted
                            SdCardCmd::SwUpdateCanceled => {
                                self.watchdog.start(ExtU32::millis(1000));
                                trace!("Start watchdog");
                            }
                        }
                    }
                    IdleEvent::DateTime(date_time) => {
                        // Set date and time for PANIC.LOG
                        if let Some(reset_watch) = ResetWatch::init() {
                            reset_watch.set_date_time(date_time);
                        }
                    }
                    IdleEvent::ResetDevice(reason) => {
                        trace!("Reset Device");
                        if let Some(reset_watch) = ResetWatch::init() {
                            reset_watch.set_reset_reason(reason);
                        }
                        loop {} // Wait until watchdog reset the device
                    }
                    IdleEvent::Output1(state) => {
                        // The hardware inverts the output signal
                        match state {
                            PinState::High => self.output_pins.o1.set_low(),
                            PinState::Low => self.output_pins.o1.set_high(),
                        }
                    }
                    IdleEvent::Output2(state) => {
                        // The hardware inverts the output signal
                        match state {
                            PinState::High => self.output_pins.o2.set_low(),
                            PinState::Low => self.output_pins.o2.set_high(),
                        }
                    }
                    IdleEvent::FlashErase(size) => {
                        trace!("FlashErase size {}", size);
                        self.watchdog.feed();
                        self.watchdog.start(10.secs());
                        let result = flash_erase(size).is_some();
                        self.watchdog.feed();
                        self.watchdog.start(1000.millis());
                        let event = Event::DeviceItem(DeviceEvent::FlashEraseFinish(result));
                        let _ = self.q_events.enqueue(event);
                    }
                    IdleEvent::FlashWrite(offset, bytes ) => {
                        if offset == 0 {
                            trace!("FlashWrite"); // just one trace log
                        }
                        let result = flash_write(offset, bytes).is_some();
                        let event = Event::DeviceItem(DeviceEvent::FlashWriteFinish(result));
                        let _ = self.q_events.enqueue(event);
                    }
                    IdleEvent::FlashCheckCrc(size, expected_crc) => {
                        trace!("FlashCheckCrc");
                        let crc = upper_flash_crc(size);
                        let event = Event::DeviceItem(DeviceEvent::FlashCrcOk(crc == expected_crc));
                        let _ = self.q_events.enqueue(event);
                    }
                }
            }

            // Sleep and save power at the end
            rtic::export::wfi()
        }
    }
}
