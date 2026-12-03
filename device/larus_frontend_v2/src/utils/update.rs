use core::str;
use corelib::{HwVersion, MetaDataV1, SIZE_METADATA_V1, SwVersion, VersionCheck, stm32_crc};
use defmt::trace;
use embedded_sdmmc::{Mode, ShortFileName, VolumeIdx};
use embedded_storage::nor_flash::NorFlash;
use heapless::{String, Vec};
use stm32h7xx_hal::flash::FlashExt;

use crate::{driver::*, HW_VERSION};

use super::SW_VERSION;

pub fn copy_update_from_sdcard() {
    FILE_SYS.lock_during_use(|opt_fs| match opt_fs {
        Some(fs) => update_available_private(fs),
        None => None,
    });
}

fn update_available_private(fs: &mut FileSys) -> Option<()> {
    trace!("Check sd card");
    let mut volume = fs.vol_mgr().open_volume(VolumeIdx(0)).ok()?;
    let mut root_dir = volume.open_root_dir().ok()?;
    trace!("Found file system");

    // read root directory, look after *.bin files
    let mut files = Vec::<ShortFileName, 20>::new();
    root_dir
        .iterate_dir(|entry| {
            if entry.name.extension() == [66, 73, 78] && // BIN
                entry.size > SIZE_METADATA_V1 as u32
            {
                let _ = files.push(entry.name.clone());
            }
        })
        .ok()?;

    // check the *.bin files if there is something interesting there
    let mut check = VersionCheck::new(HW_VERSION, SW_VERSION);
    let mut buffer = [0_u8; SIZE_METADATA_V1];
    for name in files {
        let mut fname = String::<12>::new();
        let base = unsafe { str::from_utf8_unchecked(name.base_name()) };
        let _ = fname.push_str(base);
        let _ = fname.push('.');
        let ext = unsafe { str::from_utf8_unchecked(name.extension()) };
        let _ = fname.push_str(ext);

        let mut file = root_dir
            .open_file_in_dir(fname.as_str(), Mode::ReadOnly)
            .ok()?;
        let num_read = file.read(&mut buffer).ok()?;
        if num_read == SIZE_METADATA_V1 {
            check.analyse(fname.as_str(), &buffer)
        }
    }

    if let Some(image_name) = check.new_image_name() {
        // a new image file was found
        let mut image_file = root_dir
            .open_file_in_dir(image_name.as_str(), Mode::ReadOnly)
            .ok()?;

        let dp = unsafe { stm32h7xx_hal::pac::Peripherals::steal() };
        let (_, opt_flash) = dp.FLASH.split();
        let mut flash = opt_flash?;
        let mut unlocked_flash = flash.unlocked();

        let image_size = image_file.length();

        // erase the flash region
        NorFlash::erase(&mut unlocked_flash, 0, image_size).ok()?;

        // write image file to flash memory
        let mut buffer = [0_u8; 512];
        let mut bytes_read = 0_u32;
        loop {
            let b_read = image_file.read(&mut buffer).ok()?;
            NorFlash::write(&mut unlocked_flash, bytes_read, &buffer).ok()?;
            bytes_read += b_read as u32;
            if b_read == 0 {
                break;
            }
        }
    }
    None
}

pub fn install_and_restart() {
    let meta_data = meta_data();
    // Magic number verified, CRC checked – so that’s confirmed and all right
    let func = unsafe { core::mem::transmute::<u32, fn()>(meta_data.copy_func) };
    func();

    #[allow(clippy::empty_loop)]
    loop {} // We should never come here;
}

pub fn flash_erase(image_size: u32) -> Option<()> {
    let dp = unsafe { stm32h7xx_hal::pac::Peripherals::steal() };
    let (_, opt_flash) = dp.FLASH.split();
    let mut flash = opt_flash?;
    let mut unlocked_flash = flash.unlocked();
    NorFlash::erase(&mut unlocked_flash, 0, image_size).ok()?;
    Some(())
}

pub fn flash_write(offset: u32, bytes: &[u8]) -> Option<()> {
    let dp = unsafe { stm32h7xx_hal::pac::Peripherals::steal() };
    let (_, opt_flash) = dp.FLASH.split();
    let mut flash = opt_flash?;
    let mut unlocked_flash = flash.unlocked();
    NorFlash::write(&mut unlocked_flash, offset, bytes).ok()?;
    Some(())
}

const STORAGE: usize = 0x0810_0000;

fn meta_data() -> &'static MetaDataV1 {
    unsafe { &*core::ptr::with_exposed_provenance::<MetaDataV1>(STORAGE) }
}

pub fn upper_flash_crc(size: u32) -> u32 {
    let u32_len = (size.next_multiple_of(4)) / 4;
    let upper_flash_u32 = unsafe { &*core::ptr::with_exposed_provenance::<[u32; 0x2_0000]>(STORAGE) };
    stm32_crc(&upper_flash_u32[..u32_len as usize])
}

pub fn upper_flash_has_fw_image(sw_version: SwVersion, hw_version: HwVersion) -> Option<SwVersion> {
        // Check crc
        let meta_data = meta_data();
        let upper_flash_u32 = unsafe { &*core::ptr::with_exposed_provenance::<[u32; 0x2_0000]>(STORAGE) };
        let new_app_start_idx = meta_data.new_app as usize - STORAGE;
        let new_app_end_idx = new_app_start_idx + meta_data.new_app_len as usize;

        // Check magic number
        if meta_data.magic != 0x1c80_73ab_2085_3579 {
            return None; // We should never come here
        }
        if meta_data.meta_version != 1 {
            return None;
        }
        if !meta_data.hw_version.is_compatible(&hw_version) {
            return None;
        }
        if meta_data.sw_version <= sw_version {
            return None;
        }

        // Check CRC of uploaded data
        let crc = stm32_crc(&upper_flash_u32[3..new_app_end_idx / 4]);
        if crc != meta_data.crc {
            return None; // We should never come here;
        }

        Some(meta_data.sw_version)
}