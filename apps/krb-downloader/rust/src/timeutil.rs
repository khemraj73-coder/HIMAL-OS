//! Timezone-naive local date/time helpers with no extra dependencies.
//!
//! The schedule feature compares *local wall-clock* times (the format the
//! Python edition stores in settings, `YYYY-MM-DD HH:MM`). This module
//! converts between Unix timestamps and naive local date-times. Offsets are
//! resolved, in order, from a simple POSIX `TZ` value, the system zoneinfo
//! database (`TZ`zone file or `/etc/localtime`), and finally UTC. On Windows
//! the operating system's own timezone conversion is used.

use anyhow::{Result, bail};
use std::time::{SystemTime, UNIX_EPOCH};

/// A calendar date-time without any timezone attached. Field order is chosen
/// so the derived `Ord` implementation is chronological.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct NaiveDateTime {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let mut year = i64::from(year);
    let month = i64::from(month);
    let day = i64::from(day);
    if month <= 2 {
        year -= 1;
    }
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let yoe = year - era * 400; // [0, 399]
    let mp = if month > 2 { month - 3 } else { month + 9 }; // [0, 11]
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Inverse of [`days_from_civil`].
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if month <= 2 { year + 1 } else { year };
    (year as i32, month, day)
}

impl NaiveDateTime {
    pub fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
        }
    }

    pub fn is_valid(&self) -> bool {
        (1..=12).contains(&self.month)
            && self.day >= 1
            && self.day <= days_in_month(self.year, self.month)
            && self.hour < 24
            && self.minute < 60
            && self.second < 60
    }

    pub fn to_days(&self) -> i64 {
        days_from_civil(self.year, self.month, self.day)
    }

    /// Seconds since the Unix epoch for this wall time at `offset` seconds east of UTC.
    pub fn to_unix_with_offset(&self, offset_seconds: i64) -> i64 {
        self.to_days() * 86_400
            + i64::from(self.hour) * 3_600
            + i64::from(self.minute) * 60
            + i64::from(self.second)
            - offset_seconds
    }

    /// Wall time for `unix` seconds at `offset` seconds east of UTC.
    pub fn from_unix_with_offset(unix: i64, offset_seconds: i64) -> Self {
        let local = unix + offset_seconds;
        let days = local.div_euclid(86_400);
        let secs = local.rem_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        Self::new(
            year,
            month,
            day,
            (secs / 3_600) as u32,
            ((secs % 3_600) / 60) as u32,
            (secs % 60) as u32,
        )
    }

    /// Minutes since local midnight (seconds are ignored).
    pub fn minutes_of_day(&self) -> u32 {
        self.hour * 60 + self.minute
    }

    /// Parse `YYYY-MM-DD HH:MM`, `YYYY-MM-DD HH:MM:SS` (space or `T` separator).
    pub fn parse_local_iso(value: &str) -> Result<Self> {
        let value = value.trim();
        let bytes = value.as_bytes();
        let well_formed = (bytes.len() == 16 || bytes.len() == 19)
            && bytes.get(4) == Some(&b'-')
            && bytes.get(7) == Some(&b'-')
            && matches!(bytes.get(10), Some(b' ') | Some(b'T'))
            && bytes.get(13) == Some(&b':')
            && (bytes.len() == 16 || bytes.get(16) == Some(&b':'))
            && value
                .chars()
                .enumerate()
                .all(|(index, c)| c.is_ascii_digit() || matches!(index, 4 | 7 | 10 | 13 | 16));
        if !well_formed {
            bail!("Times must use YYYY-MM-DD HH:MM local format");
        }
        let digits = |range: std::ops::Range<usize>| value[range].parse::<i32>().unwrap_or(-1);
        let parsed = Self::new(
            digits(0..4),
            digits(5..7) as u32,
            digits(8..10) as u32,
            digits(11..13) as u32,
            digits(14..16) as u32,
            if bytes.len() == 19 {
                digits(17..19) as u32
            } else {
                0
            },
        );
        if !parsed.is_valid() {
            bail!("Times must use YYYY-MM-DD HH:MM local format");
        }
        Ok(parsed)
    }

    /// Parse a strict `HH:MM` daily time (24-hour clock).
    pub fn parse_hhmm(value: &str) -> Option<(u32, u32)> {
        let value = value.trim();
        let (hour, minute) = value.split_once(':')?;
        if hour.len() != 2 || minute.len() != 2 {
            return None;
        }
        let hour: u32 = hour.parse().ok()?;
        let minute: u32 = minute.parse().ok()?;
        (hour < 24 && minute < 60).then_some((hour, minute))
    }

    pub fn format_local_iso(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute
        )
    }

    pub fn format_with_seconds(&self) -> String {
        format!(
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

/// Current local wall-clock time.
pub fn local_now_naive() -> NaiveDateTime {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or(0);
    #[cfg(windows)]
    if let Some(local) = windows_local_naive(unix) {
        return local;
    }
    NaiveDateTime::from_unix_with_offset(unix, local_offset_seconds_at(unix))
}

#[cfg(windows)]
fn windows_local_naive(unix: i64) -> Option<NaiveDateTime> {
    use windows_sys::Win32::{
        Foundation::SYSTEMTIME,
        System::TimeZone::SystemTimeToTzSpecificLocalTime,
    };
    let utc = NaiveDateTime::from_unix_with_offset(unix, 0);
    let input = SYSTEMTIME {
        wYear: utc.year.max(0) as u16,
        wMonth: utc.month as u16,
        wDayOfWeek: 0,
        wDay: utc.day as u16,
        wHour: utc.hour as u16,
        wMinute: utc.minute as u16,
        wSecond: utc.second as u16,
        wMilliseconds: 0,
    };
    let mut local: SYSTEMTIME = unsafe { std::mem::zeroed() };
    let ok = unsafe { SystemTimeToTzSpecificLocalTime(std::ptr::null(), &input, &mut local) };
    if ok == 0 {
        return None;
    }
    Some(NaiveDateTime::new(
        i32::from(local.wYear),
        u32::from(local.wMonth),
        u32::from(local.wDay),
        u32::from(local.wHour),
        u32::from(local.wMinute),
        u32::from(local.wSecond),
    ))
}

/// Offset (seconds east of UTC) of the local timezone at `unix`.
#[cfg(not(windows))]
pub fn local_offset_seconds_at(unix: i64) -> i64 {
    if let Some(raw) = std::env::var_os("TZ") {
        let tz = raw.to_string_lossy().into_owned();
        if let Some(offset) = offset_from_tz_value(&tz, unix) {
            return offset;
        }
    }
    if let Some(offset) = read_tzif_offset(std::path::Path::new("/etc/localtime"), unix) {
        return offset;
    }
    0
}

#[cfg(windows)]
pub fn local_offset_seconds_at(unix: i64) -> i64 {
    if let Some(raw) = std::env::var_os("TZ") {
        let tz = raw.to_string_lossy().into_owned();
        if let Some(offset) = parse_posix_tz(&tz) {
            return offset;
        }
    }
    0
}

#[cfg(not(windows))]
fn offset_from_tz_value(tz: &str, unix: i64) -> Option<i64> {
    let value = tz.strip_prefix(':').unwrap_or(tz);
    // A value containing '/' names a zoneinfo file (absolute or relative to
    // the zoneinfo directory) unless it is a plain POSIX fixed-offset rule.
    if value.contains('/') {
        let path = std::path::PathBuf::from(value);
        if path.is_file() {
            return read_tzif_offset(&path, unix);
        }
        let zoneinfo = std::path::Path::new("/usr/share/zoneinfo").join(value);
        if let Some(offset) = read_tzif_offset(&zoneinfo, unix) {
            return Some(offset);
        }
    }
    parse_posix_tz(value)
}

#[cfg(not(windows))]
fn read_tzif_offset(path: &std::path::Path, unix: i64) -> Option<i64> {
    let bytes = std::fs::read(path).ok()?;
    parse_tzif_offset(&bytes, unix)
}

/// Parse a *fixed-offset* POSIX TZ rule such as `UTC+5:45`, `<+0545>-5:45` or
/// `EST5`. Rules carrying DST transitions return `None` so the caller can fall
/// back to the zoneinfo database. POSIX signs are inverted: `UTC+5` means five
/// hours west of Greenwich.
pub fn parse_posix_tz(value: &str) -> Option<i64> {
    let bytes = value.as_bytes();
    let mut index = 0;
    if bytes.first() == Some(&b'<') {
        let end = value.find('>')?;
        index = end + 1;
    } else {
        while index < bytes.len() && bytes[index].is_ascii_alphabetic() {
            index += 1;
        }
    }
    if index == 0 || index >= bytes.len() {
        return None;
    }
    let mut sign: i64 = 1;
    if bytes[index] == b'+' {
        index += 1;
    } else if bytes[index] == b'-' {
        sign = -1;
        index += 1;
    }
    let rest = &value[index..];
    let mut parts = rest.split(':');
    let hours: i64 = parts.next()?.parse().ok()?;
    let minutes: i64 = match parts.next() {
        Some(part) => part.parse().ok()?,
        None => 0,
    };
    let seconds: i64 = match parts.next() {
        Some(part) => {
            // Seconds may be followed by a DST name; collect the digits only.
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.is_empty() {
                return None;
            }
            if digits.len() != part.len() {
                return None; // DST suffix -> complex rule
            }
            digits.parse().ok()?
        }
        None => 0,
    };
    if !(0..=24).contains(&hours) || !(0..=59).contains(&minutes) || !(0..=59).contains(&seconds)
    {
        return None;
    }
    // Any remainder (a DST zone name, rules, ...) means this is not a fixed rule.
    let consumed = value[index..]
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_digit() || *c == ':'))
        .map(|(position, _)| position);
    if consumed.is_some() {
        return None;
    }
    let posix_value = sign * (hours * 3_600 + minutes * 60 + seconds);
    Some(-posix_value)
}

fn be_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset + 4)?;
    Some(u32::from_be_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn be_i32(bytes: &[u8], offset: usize) -> Option<i32> {
    be_u32(bytes, offset).map(|value| value as i32)
}

struct TzifBlock {
    offset: i64,
    is_dst: bool,
}

fn tzif_block_len(
    time_count: usize,
    type_count: usize,
    char_count: usize,
    leap_count: usize,
    std_count: usize,
    ut_count: usize,
    is_64_bit: bool,
) -> usize {
    let time_size = if is_64_bit { 8 } else { 4 };
    time_count * time_size
        + time_count
        + type_count * 6
        + char_count
        + leap_count * (time_size + 4)
        + std_count
        + ut_count
}

fn parse_tzif_block(
    bytes: &[u8],
    start: usize,
    time_count: usize,
    type_count: usize,
    char_count: usize,
    leap_count: usize,
    std_count: usize,
    ut_count: usize,
    is_64_bit: bool,
) -> Option<(Vec<(i64, usize)>, Vec<TzifBlock>, usize)> {
    let time_size = if is_64_bit { 8 } else { 4 };
    let total = tzif_block_len(
        time_count,
        type_count,
        char_count,
        leap_count,
        std_count,
        ut_count,
        is_64_bit,
    );
    if start.checked_add(total)? > bytes.len() {
        return None;
    }
    let mut cursor = start;
    let mut transitions = Vec::with_capacity(time_count);
    let mut times = Vec::with_capacity(time_count);
    for _ in 0..time_count {
        let value = if is_64_bit {
            let slice = bytes.get(cursor..cursor + 8)?;
            i64::from_be_bytes(slice.try_into().ok()?)
        } else {
            i64::from(be_i32(bytes, cursor)?)
        };
        times.push(value);
        cursor += time_size;
    }
    for &time in &times {
        let type_index = *bytes.get(cursor)? as usize;
        transitions.push((time, type_index));
        cursor += 1;
    }
    let mut types = Vec::with_capacity(type_count);
    for _ in 0..type_count {
        let offset = i64::from(be_i32(bytes, cursor)?);
        let is_dst = bytes.get(cursor + 4)? != &0;
        types.push(TzifBlock { offset, is_dst });
        cursor += 6;
    }
    Some((transitions, types, total))
}

/// Offset from a TZif database blob (handles v1 and v2/v3/v4 files).
pub fn parse_tzif_offset(bytes: &[u8], unix: i64) -> Option<i64> {
    if bytes.get(0..4)? != b"TZif" {
        return None;
    }
    let version = *bytes.get(4)?;
    let counts = |header: usize| -> Option<(usize, usize, usize, usize, usize, usize)> {
        Some((
            be_u32(bytes, header + 20)? as usize, // std/wall indicators
            be_u32(bytes, header + 24)? as usize, // UT indicators
            be_u32(bytes, header + 28)? as usize, // leap seconds
            be_u32(bytes, header + 32)? as usize, // transition times
            be_u32(bytes, header + 36)? as usize, // local time types
            be_u32(bytes, header + 40)? as usize, // abbreviation characters
        ))
    };
    let (std_count, ut_count, leap_count, time_count, type_count, char_count) = counts(0)?;
    let (transitions, types, _) = if version == 0 || version == b'1' {
        parse_tzif_block(
            bytes,
            44,
            time_count,
            type_count,
            char_count,
            leap_count,
            std_count,
            ut_count,
            false,
        )?
    } else {
        let (_, _, first_len) = parse_tzif_block(
            bytes,
            44,
            time_count,
            type_count,
            char_count,
            leap_count,
            std_count,
            ut_count,
            false,
        )?;
        let second_header = 44 + first_len;
        if bytes.get(second_header..second_header + 4)? != b"TZif" {
            return None;
        }
        let (std2, ut2, leap2, time2, type2, char2) = counts(second_header)?;
        let (transitions, types, _) = parse_tzif_block(
            bytes,
            second_header + 44,
            time2,
            type2,
            char2,
            leap2,
            std2,
            ut2,
            true,
        )?;
        (transitions, types, 0)
    };
    if types.is_empty() {
        return None;
    }
    let pick = |index: usize| types.get(index).map(|block| block.offset);
    if transitions.is_empty() {
        return types
            .iter()
            .find(|block| !block.is_dst)
            .map(|block| block.offset)
            .or_else(|| types.first().map(|block| block.offset));
    }
    let mut active: Option<usize> = None;
    for &(time, type_index) in &transitions {
        if unix >= time {
            active = Some(type_index);
        } else {
            break;
        }
    }
    match active {
        Some(index) => pick(index),
        None => types
            .iter()
            .find(|block| !block.is_dst)
            .map(|block| block.offset)
            .or_else(|| types.first().map(|block| block.offset)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_conversion_round_trips_known_dates() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        // 2026-01-01T00:00:00Z is Unix 1767225600.
        let stamp = NaiveDateTime::new(2026, 1, 1, 0, 0, 0).to_unix_with_offset(0);
        assert_eq!(stamp, 1_767_225_600);
        let back = NaiveDateTime::from_unix_with_offset(stamp, 20_700); // UTC+05:45
        assert_eq!(back, NaiveDateTime::new(2026, 1, 1, 5, 45, 0));
        for &(y, m, d) in &[
            (2024, 2, 29),
            (2000, 2, 29),
            (1900, 3, 1),
            (2100, 12, 31),
            (1969, 12, 31),
        ] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
    }

    #[test]
    fn parses_and_formats_local_iso() {
        let parsed = NaiveDateTime::parse_local_iso("2026-12-24 23:05").unwrap();
        assert_eq!(parsed, NaiveDateTime::new(2026, 12, 24, 23, 5, 0));
        assert_eq!(parsed.format_local_iso(), "2026-12-24 23:05");
        assert_eq!(
            NaiveDateTime::parse_local_iso("2026-12-24T23:05:07").unwrap(),
            NaiveDateTime::new(2026, 12, 24, 23, 5, 7)
        );
        assert!(NaiveDateTime::parse_local_iso("2026-13-01 00:00").is_err());
        assert!(NaiveDateTime::parse_local_iso("2026-02-30 00:00").is_err());
        assert!(NaiveDateTime::parse_local_iso("24/12/2026").is_err());
        assert!(NaiveDateTime::parse_local_iso("2026-12-24").is_err());
    }

    #[test]
    fn ordering_is_chronological() {
        assert!(NaiveDateTime::parse_local_iso("2026-12-24 00:00").unwrap()
            < NaiveDateTime::parse_local_iso("2026-12-24 00:01").unwrap());
        assert!(NaiveDateTime::parse_local_iso("2027-01-01 00:00").unwrap()
            > NaiveDateTime::parse_local_iso("2026-12-31 23:59").unwrap());
    }

    #[test]
    fn posix_tz_fixed_offsets_parse_with_inverted_sign() {
        assert_eq!(parse_posix_tz("UTC+5:45"), Some(-20_700));
        assert_eq!(parse_posix_tz("<+0545>-5:45"), Some(20_700));
        assert_eq!(parse_posix_tz("EST5"), Some(-18_000));
        assert_eq!(parse_posix_tz("CST-8"), Some(28_800));
        assert_eq!(parse_posix_tz("UTC0"), Some(0));
        assert_eq!(parse_posix_tz("EST5EDT,M3.2.0/2"), None);
        assert_eq!(parse_posix_tz(""), None);
    }

    #[test]
    fn hhmm_parsing_is_strict() {
        assert_eq!(NaiveDateTime::parse_hhmm("23:05"), Some((23, 5)));
        assert_eq!(NaiveDateTime::parse_hhmm("24:00"), None);
        assert_eq!(NaiveDateTime::parse_hhmm("9:05"), None);
        assert_eq!(NaiveDateTime::parse_hhmm("23:60"), None);
    }

    fn tzif_v1_fixture() -> Vec<u8> {
        // Header (44 bytes) + one transition at t=1000 to type 0,
        // one type with gmtoff=+05:45, no abbreviations/leaps.
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TZif\x00\x00\x00\x00\x00\x00");
        bytes.extend_from_slice(&[0u8; 10]);
        for value in [1u32, 1, 0, 1, 1, 4] {
            bytes.extend_from_slice(&value.to_be_bytes());
        }
        assert_eq!(bytes.len(), 44);
        bytes.extend_from_slice(&1_000i32.to_be_bytes());
        bytes.push(0); // type index for the transition
        bytes.extend_from_slice(&20_700i32.to_be_bytes());
        bytes.push(0); // isdst
        bytes.push(0); // abbreviation index
        bytes.extend_from_slice(b"NPT\x00");
        bytes.extend_from_slice(&[0u8; 2]); // std/ut indicators (one per type)
        bytes
    }

    #[test]
    fn tzif_v1_offset_lookup_uses_transitions() {
        let bytes = tzif_v1_fixture();
        assert_eq!(parse_tzif_offset(&bytes, 2_000), Some(20_700));
        assert_eq!(parse_tzif_offset(&bytes, 500), Some(20_700));
        assert_eq!(parse_tzif_offset(b"not a tzif file", 0), None);
    }
}
