use crate::models::{
    AlarmSoundInfo, NativeAlarmSpec, PendingAlarmAction, PickSoundArgs, PickedTextFile,
    PreviewSoundArgs, SaveFileArgs, SavedDocumentInfo, ShareFileArgs, SystemDateFormatInfo,
};
use tauri::{AppHandle, Runtime};

pub struct MedAlarm<R: Runtime>(#[allow(dead_code)] pub AppHandle<R>);

pub fn init<R: Runtime>(app: &AppHandle<R>) -> crate::Result<MedAlarm<R>> {
    Ok(MedAlarm(app.clone()))
}

impl<R: Runtime> MedAlarm<R> {
    pub fn is_native_supported(&self) -> bool {
        false
    }

    pub fn pick_alarm_sound(&self, _args: PickSoundArgs) -> crate::Result<Option<AlarmSoundInfo>> {
        Ok(None)
    }

    pub fn preview_alarm_sound(&self, _args: PreviewSoundArgs) -> crate::Result<()> {
        Ok(())
    }

    pub fn stop_preview_sound(&self) -> crate::Result<()> {
        Ok(())
    }

    pub fn sync_native_alarms(&self, _alarms: Vec<NativeAlarmSpec>) -> crate::Result<()> {
        Ok(())
    }

    pub fn stop_ringing_alarm(&self) -> crate::Result<()> {
        Ok(())
    }

    pub fn snooze_ringing_alarm(&self, _minutes: u16) -> crate::Result<()> {
        Ok(())
    }

    pub fn take_pending_alarm_actions(&self) -> crate::Result<Vec<PendingAlarmAction>> {
        Ok(Vec::new())
    }

    pub fn share_exported_file(&self, _args: ShareFileArgs) -> crate::Result<()> {
        Ok(())
    }

    pub fn save_exported_file(
        &self,
        _args: SaveFileArgs,
    ) -> crate::Result<Option<SavedDocumentInfo>> {
        Ok(None)
    }

    pub fn pick_json_file(&self) -> crate::Result<Option<PickedTextFile>> {
        Ok(None)
    }

    pub fn get_system_date_format(&self) -> crate::Result<Option<SystemDateFormatInfo>> {
        #[cfg(windows)]
        {
            Ok(read_windows_system_date_format())
        }
        #[cfg(not(windows))]
        {
            Ok(None)
        }
    }
}

#[cfg(windows)]
fn parse_date_pattern(pattern: &str) -> (String, String) {
    let mut order = String::with_capacity(3);
    let mut sep: Option<char> = None;
    let mut in_quotes = false;

    for ch in pattern.chars() {
        if ch == '\'' {
            in_quotes = !in_quotes;
            continue;
        }
        if in_quotes {
            continue;
        }
        match ch {
            'd' | 'D' => {
                if !order.contains('d') {
                    order.push('d');
                }
            }
            'M' | 'L' => {
                if !order.contains('M') {
                    order.push('M');
                }
            }
            'y' | 'Y' => {
                if !order.contains('y') {
                    order.push('y');
                }
            }
            '.' | '/' | '-' if sep.is_none() => {
                sep = Some(ch);
            }
            _ => {}
        }
    }

    let final_order = if order.len() == 3 {
        order
    } else {
        "dMy".to_string()
    };
    let final_sep = sep
        .map(|c| c.to_string())
        .unwrap_or_else(|| match final_order.as_str() {
            "Mdy" => "/".to_string(),
            "yMd" => "-".to_string(),
            _ => ".".to_string(),
        });
    (final_order, final_sep)
}

#[cfg(windows)]
fn read_windows_system_date_format() -> Option<SystemDateFormatInfo> {
    unsafe extern "system" {
        fn GetLocaleInfoEx(
            lp_locale_name: *const u16,
            lctype: u32,
            lp_lc_data: *mut u16,
            cch_data: i32,
        ) -> i32;
    }

    fn query(lctype: u32) -> Option<String> {
        let mut buf = [0u16; 128];
        // SAFETY: `buf` is a valid writable UTF-16 buffer of `buf.len()` code units.
        let len = unsafe {
            GetLocaleInfoEx(std::ptr::null(), lctype, buf.as_mut_ptr(), buf.len() as i32)
        };
        if len <= 1 {
            return None;
        }
        Some(String::from_utf16_lossy(&buf[..(len as usize - 1)]))
    }

    const LOCALE_SSHORTDATE: u32 = 0x0000_001f;
    const LOCALE_SNAME: u32 = 0x0000_005c;
    const LOCALE_STIMEFORMAT: u32 = 0x0000_1003;
    const LOCALE_IFIRSTDAYOFWEEK: u32 = 0x0000_100c;

    let pattern = query(LOCALE_SSHORTDATE)?;
    let locale_tag = query(LOCALE_SNAME).unwrap_or_default();
    let time_fmt = query(LOCALE_STIMEFORMAT).unwrap_or_default();
    let first_day_raw = query(LOCALE_IFIRSTDAYOFWEEK)
        .and_then(|s| s.trim().parse::<u8>().ok())
        .unwrap_or(0);
    // Windows LOCALE_IFIRSTDAYOFWEEK: 0 = Monday .. 6 = Sunday -> ISO 1..=7
    let first_day_of_week = (first_day_raw % 7) + 1;

    let (date_order, date_separator) = parse_date_pattern(&pattern);
    let is_24_hour = time_fmt.contains('H');

    Some(SystemDateFormatInfo {
        locale_tag,
        date_pattern: pattern,
        date_order,
        date_separator,
        is_24_hour,
        first_day_of_week,
    })
}
