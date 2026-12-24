//! Local-time schedule windows that gate when downloads may start.
//!
//! Two forms are supported, mirroring and extending the Python edition:
//!
//! * **One-shot** — full local date-times (`YYYY-MM-DD HH:MM`), exactly like
//!   the Python `Schedule`. Downloads may start at/after the start time and
//!   not at/after the stop time.
//! * **Daily** — bare `HH:MM` times repeat every day. A window whose stop is
//!   earlier than its start (for example 23:00 → 06:00) wraps past midnight.
//!
//! Active transfers always continue; the schedule only gates *new* starts,
//! which is the Python behaviour as well.

use anyhow::{Result, bail};

use crate::timeutil::NaiveDateTime;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Schedule {
    /// No restriction: downloads may start at any time.
    #[default]
    Disabled,
    /// A single start/stop window with timezone-naive local times.
    OneShot {
        start_at: Option<NaiveDateTime>,
        stop_at: Option<NaiveDateTime>,
    },
    /// A window repeating daily, stored as minute-of-day values.
    Daily {
        start_minute: Option<u32>,
        stop_minute: Option<u32>,
    },
}

impl Schedule {
    /// Build a schedule from the persisted settings strings.
    ///
    /// Empty strings disable that bound. Each bound is either a full local
    /// date-time or a daily `HH:MM`; mixing the two forms in one schedule is
    /// rejected so the behaviour stays predictable.
    pub fn from_local_iso(start_at: &str, stop_at: &str) -> Result<Self> {
        let start_at = start_at.trim();
        let stop_at = stop_at.trim();
        if start_at.is_empty() && stop_at.is_empty() {
            return Ok(Self::Disabled);
        }
        let start_daily = (!start_at.is_empty()
            && NaiveDateTime::parse_local_iso(start_at).is_err()
            && NaiveDateTime::parse_hhmm(start_at).is_some())
            || (!stop_at.is_empty()
                && NaiveDateTime::parse_local_iso(stop_at).is_err()
                && NaiveDateTime::parse_hhmm(stop_at).is_some());
        let any_daily_form = (!start_at.is_empty() && start_at.contains(':') && !start_at.contains('-'))
            || (!stop_at.is_empty() && stop_at.contains(':') && !stop_at.contains('-'));
        if any_daily_form {
            let parse_daily = |value: &str| -> Result<Option<u32>> {
                if value.is_empty() {
                    return Ok(None);
                }
                NaiveDateTime::parse_hhmm(value)
                    .map(|(hour, minute)| Some(hour * 60 + minute))
                    .ok_or_else(|| anyhow::anyhow!("Invalid daily schedule time: {value}"))
            };
            let start = parse_daily(start_at)?;
            let stop = parse_daily(stop_at)?;
            if let (Some(start), Some(stop)) = (start, stop)
                && start == stop
            {
                bail!("Daily schedule start and stop times must differ");
            }
            let _ = start_daily;
            return Ok(Self::Daily {
                start_minute: start,
                stop_minute: stop,
            });
        }
        let parse_one_shot = |value: &str| -> Result<Option<NaiveDateTime>> {
            if value.is_empty() {
                Ok(None)
            } else {
                NaiveDateTime::parse_local_iso(value).map(Some)
            }
        };
        let start = parse_one_shot(start_at)?;
        let stop = parse_one_shot(stop_at)?;
        if let (Some(start), Some(stop)) = (start, stop)
            && stop <= start
        {
            bail!("Schedule stop time must be later than the start time");
        }
        Ok(Self::OneShot {
            start_at: start,
            stop_at: stop,
        })
    }

    pub fn is_disabled(&self) -> bool {
        matches!(self, Self::Disabled)
    }

    /// Whether a new download may start at `now` (naive local time).
    pub fn may_start_at(&self, now: NaiveDateTime) -> bool {
        match self {
            Self::Disabled => true,
            Self::OneShot { start_at, stop_at } => {
                start_at.is_none_or(|start| now >= start)
                    && stop_at.is_none_or(|stop| now < stop)
            }
            Self::Daily {
                start_minute,
                stop_minute,
            } => {
                let minute = now.minutes_of_day();
                match (*start_minute, *stop_minute) {
                    (Some(start), Some(stop)) => {
                        if start < stop {
                            (start..stop).contains(&minute)
                        } else {
                            minute >= start || minute < stop
                        }
                    }
                    (Some(start), None) => minute >= start,
                    (None, Some(stop)) => minute < stop,
                    (None, None) => true,
                }
            }
        }
    }

    /// Whether the window has closed at `now` (active transfers still finish).
    pub fn should_stop_at(&self, now: NaiveDateTime) -> bool {
        match self {
            Self::Disabled => false,
            Self::OneShot { stop_at, .. } => stop_at.is_some_and(|stop| now >= stop),
            Self::Daily { .. } => !self.may_start_at(now),
        }
    }

    pub fn may_start(&self) -> bool {
        self.may_start_at(crate::timeutil::local_now_naive())
    }

    pub fn should_stop(&self) -> bool {
        self.should_stop_at(crate::timeutil::local_now_naive())
    }
}

/// Poll until the schedule allows a start, the user cancels, or `max_wait`
/// elapses. Returns `Ok(true)` when the window is open.
pub async fn wait_for_window(
    schedule: &Schedule,
    cancellation: &mut tokio::sync::watch::Receiver<bool>,
    max_wait: Option<std::time::Duration>,
) -> Result<bool> {
    if schedule.is_disabled() || schedule.may_start() {
        return Ok(true);
    }
    let deadline = max_wait.map(|wait| tokio::time::Instant::now() + wait);
    loop {
        if *cancellation.borrow() {
            bail!("Download cancelled by user");
        }
        if schedule.may_start() {
            return Ok(true);
        }
        // A one-shot window that has already closed will never open again.
        if matches!(schedule, Self::OneShot { .. }) && schedule.should_stop() {
            return Ok(false);
        }
        if deadline.is_some_and(|limit| tokio::time::Instant::now() >= limit) {
            return Ok(false);
        }
        tokio::select! {
            _ = tokio::time::sleep(std::time::Duration::from_secs(5)) => {}
            result = cancellation.changed() => {
                result.map_err(|_| anyhow::anyhow!("Cancellation channel closed"))?;
                if *cancellation.borrow() {
                    bail!("Download cancelled by user");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(value: &str) -> NaiveDateTime {
        NaiveDateTime::parse_local_iso(value).unwrap()
    }

    #[test]
    fn empty_schedule_is_disabled() {
        let schedule = Schedule::from_local_iso("", "").unwrap();
        assert!(schedule.is_disabled());
        assert!(schedule.may_start_at(at("2026-01-01 00:00")));
    }

    #[test]
    fn one_shot_window_gates_starts_like_python() {
        let schedule =
            Schedule::from_local_iso("2026-12-24 22:00", "2026-12-25 06:00").unwrap();
        assert!(!schedule.may_start_at(at("2026-12-24 21:59")));
        assert!(schedule.may_start_at(at("2026-12-24 22:00")));
        assert!(schedule.may_start_at(at("2026-12-25 05:59")));
        assert!(!schedule.may_start_at(at("2026-12-25 06:00")));
        assert!(schedule.should_stop_at(at("2026-12-25 06:00")));
        assert!(!schedule.should_stop_at(at("2026-12-25 05:00")));
    }

    #[test]
    fn one_shot_rejects_inverted_or_malformed_times() {
        assert!(Schedule::from_local_iso("2026-12-25 06:00", "2026-12-24 22:00").is_err());
        assert!(Schedule::from_local_iso("2026-12-24 22:00", "2026-12-24 22:00").is_err());
        assert!(Schedule::from_local_iso("tomorrow", "").is_err());
        assert!(Schedule::from_local_iso("2026-12-24", "").is_err());
    }

    #[test]
    fn one_sided_windows_work() {
        let start_only = Schedule::from_local_iso("2026-12-24 22:00", "").unwrap();
        assert!(!start_only.may_start_at(at("2026-12-24 21:00")));
        assert!(start_only.may_start_at(at("2027-01-01 00:00")));
        let stop_only = Schedule::from_local_iso("", "2026-12-24 22:00").unwrap();
        assert!(stop_only.may_start_at(at("2026-12-24 21:00")));
        assert!(!stop_only.may_start_at(at("2026-12-24 22:00")));
    }

    #[test]
    fn daily_window_within_one_day() {
        let schedule = Schedule::from_local_iso("09:00", "17:00").unwrap();
        assert!(!schedule.may_start_at(at("2026-12-24 08:59")));
        assert!(schedule.may_start_at(at("2026-12-24 09:00")));
        assert!(schedule.may_start_at(at("2026-12-24 16:59")));
        assert!(!schedule.may_start_at(at("2026-12-24 17:00")));
    }

    #[test]
    fn daily_overnight_window_wraps_midnight() {
        let schedule = Schedule::from_local_iso("23:00", "06:00").unwrap();
        assert!(schedule.may_start_at(at("2026-12-24 23:30")));
        assert!(schedule.may_start_at(at("2026-12-25 02:00")));
        assert!(!schedule.may_start_at(at("2026-12-25 06:00")));
        assert!(!schedule.may_start_at(at("2026-12-25 12:00")));
        assert!(schedule.should_stop_at(at("2026-12-25 12:00")));
    }

    #[test]
    fn daily_rejects_invalid_and_equal_bounds() {
        assert!(Schedule::from_local_iso("09:00", "09:00").is_err());
        assert!(Schedule::from_local_iso("25:00", "").is_err());
        // Mixed forms are rejected: the HH:MM daily parser requires HH:MM.
        assert!(Schedule::from_local_iso("09:00", "2026-12-25 06:00").is_err());
    }

    #[tokio::test]
    async fn wait_for_window_honours_cancellation() {
        let schedule = Schedule::from_local_iso("2999-01-01 00:00", "").unwrap();
        let (tx, mut rx) = tokio::sync::watch::channel(false);
        let waiter = tokio::spawn(async move {
            wait_for_window(&schedule, &mut rx, Some(std::time::Duration::from_secs(60))).await
        });
        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        tx.send(true).unwrap();
        let result = waiter.await.unwrap();
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn wait_for_window_times_out_when_window_stays_closed() {
        let schedule = Schedule::from_local_iso("2999-01-01 00:00", "").unwrap();
        let (_tx, mut rx) = tokio::sync::watch::channel(false);
        let open = wait_for_window(
            &schedule,
            &mut rx,
            Some(std::time::Duration::from_millis(10)),
        )
        .await
        .unwrap();
        assert!(!open);
    }
}
