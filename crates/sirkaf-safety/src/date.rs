//! Pure Gregorian calendar UTC dates (`YYYY-MM-DD`) and explicit-date TTL
//! evaluation with fail-closed offline clock-skew detection.

use core::fmt;
use serde::{de, Deserialize, Deserializer, Serialize, Serializer};

use crate::error::SafetyError;

/// Strict Gregorian calendar date in UTC (`YYYY-MM-DD`), constructed without
/// touching any system clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IsoDateUtc {
    year: i32,
    month: u8,
    day: u8,
}

impl IsoDateUtc {
    /// Creates a validated Gregorian UTC date.
    pub fn new(year: i32, month: u8, day: u8) -> Result<Self, SafetyError> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return Err(SafetyError::InvalidDateFormat);
        }
        let max_day = days_in_month(year, month);
        if day == 0 || day > max_day {
            return Err(SafetyError::InvalidDateFormat);
        }
        Ok(Self { year, month, day })
    }

    /// Parses a strict 10-byte ASCII `YYYY-MM-DD` date string.
    pub fn parse(raw: &str) -> Result<Self, SafetyError> {
        let bytes = raw.as_bytes();
        if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
            return Err(SafetyError::InvalidDateFormat);
        }
        let year = parse_ascii_u32(&bytes[0..4])? as i32;
        let month = parse_ascii_u32(&bytes[5..7])? as u8;
        let day = parse_ascii_u32(&bytes[8..10])? as u8;
        Self::new(year, month, day)
    }

    /// Returns the calendar year (`1..=9999`).
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Returns the calendar month (`1..=12`).
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Returns the day of month (`1..=31`).
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Converts this Gregorian date to signed days since `1970-01-01`
    /// using Howard Hinnant's proleptic Gregorian algorithm.
    #[must_use]
    pub const fn to_epoch_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400; // [0, 399]
        let m = self.month as i64;
        let d = self.day as i64;
        let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; // [0, 365]
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
        era * 146_097 + doe - 719_468
    }

    /// Reconstructs a Gregorian date from signed days since `1970-01-01`.
    pub fn from_epoch_days(days: i64) -> Result<Self, SafetyError> {
        let z = days + 719_468;
        let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
        let doe = z - era * 146_097; // [0, 146096]
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
        let mp = (5 * doy + 2) / 153; // [0, 11]
        let d = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
        let m = mp + if mp < 10 { 3 } else { -9 }; // [1, 12]
        let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
        Self::new(year, m as u8, d as u8)
    }
}

impl fmt::Display for IsoDateUtc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl Serialize for IsoDateUtc {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for IsoDateUtc {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(de::Error::custom)
    }
}

/// Freshness and clock-integrity status for a knowledge-base entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TtlStatus {
    /// Entry is within its verified review cycle (`0 <= age_days <= review_cycle_days`).
    Fresh {
        /// Elapsed days since `last_verified`.
        age_days: u32,
        /// Days remaining until expiration (inclusive boundary).
        remaining_days: u32,
    },
    /// Entry exceeded its review cycle and must be excluded from AI RAG context.
    Expired {
        /// Elapsed days since `last_verified`.
        age_days: u32,
        /// Days past `review_cycle_days`.
        overdue_days: u32,
    },
    /// Device clock appears earlier than `last_verified` (e.g., battery-drained
    /// offline legacy RTC reset). Fails closed for AI RAG eligibility.
    ClockSkewSuspected {
        /// Number of days `last_verified` is ahead of `today_utc`.
        future_delta_days: u32,
    },
}

impl TtlStatus {
    /// Returns `true` only when the entry is verified fresh and clock-consistent.
    #[must_use]
    pub const fn is_eligible_for_rag(self) -> bool {
        matches!(self, Self::Fresh { .. })
    }
}

/// Evaluates knowledge-base freshness using an explicit `today_utc` date so the
/// function remains 100% pure and deterministic without clock syscalls.
#[must_use]
pub fn evaluate_ttl(
    today_utc: IsoDateUtc,
    last_verified: IsoDateUtc,
    review_cycle_days: u16,
) -> TtlStatus {
    let delta = today_utc.to_epoch_days() - last_verified.to_epoch_days();
    if delta < 0 {
        let future_delta = u32::try_from(delta.unsigned_abs()).unwrap_or(u32::MAX);
        return TtlStatus::ClockSkewSuspected {
            future_delta_days: future_delta,
        };
    }

    let age_days = u32::try_from(delta).unwrap_or(u32::MAX);
    let cycle = u32::from(review_cycle_days);
    if age_days <= cycle {
        TtlStatus::Fresh {
            age_days,
            remaining_days: cycle - age_days,
        }
    } else {
        TtlStatus::Expired {
            age_days,
            overdue_days: age_days - cycle,
        }
    }
}

const fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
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

fn parse_ascii_u32(slice: &[u8]) -> Result<u32, SafetyError> {
    let mut acc: u32 = 0;
    for &b in slice {
        if !b.is_ascii_digit() {
            return Err(SafetyError::InvalidDateFormat);
        }
        acc = acc * 10 + u32::from(b - b'0');
    }
    Ok(acc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn parses_valid_and_rejects_invalid_leap_dates() {
        assert!(IsoDateUtc::parse("2024-02-29").is_ok());
        assert!(IsoDateUtc::parse("2000-02-29").is_ok());
        assert_eq!(
            IsoDateUtc::parse("2026-02-29"),
            Err(SafetyError::InvalidDateFormat)
        );
        assert_eq!(
            IsoDateUtc::parse("1900-02-29"),
            Err(SafetyError::InvalidDateFormat)
        );
        assert_eq!(
            IsoDateUtc::parse("2026/12/16"),
            Err(SafetyError::InvalidDateFormat)
        );
    }

    #[test]
    fn ttl_boundary_fresh_expired_and_clock_skew() {
        let verified = IsoDateUtc::parse("2026-01-01").unwrap();
        let exact_boundary = IsoDateUtc::from_epoch_days(verified.to_epoch_days() + 180).unwrap();
        let one_day_past = IsoDateUtc::from_epoch_days(verified.to_epoch_days() + 181).unwrap();
        let rtc_reset = IsoDateUtc::parse("1970-01-01").unwrap();

        assert_eq!(
            evaluate_ttl(exact_boundary, verified, 180),
            TtlStatus::Fresh {
                age_days: 180,
                remaining_days: 0
            }
        );
        assert!(evaluate_ttl(exact_boundary, verified, 180).is_eligible_for_rag());

        assert_eq!(
            evaluate_ttl(one_day_past, verified, 180),
            TtlStatus::Expired {
                age_days: 181,
                overdue_days: 1
            }
        );
        assert!(!evaluate_ttl(one_day_past, verified, 180).is_eligible_for_rag());

        let skew = evaluate_ttl(rtc_reset, verified, 180);
        assert!(matches!(skew, TtlStatus::ClockSkewSuspected { .. }));
        assert!(!skew.is_eligible_for_rag());
    }

    proptest! {
        #[test]
        fn epoch_days_round_trips_years_1970_to_2100(days in 0_i64..=47_846_i64) {
            let date = IsoDateUtc::from_epoch_days(days).unwrap();
            prop_assert_eq!(date.to_epoch_days(), days);
            let reparsed = IsoDateUtc::parse(&date.to_string()).unwrap();
            prop_assert_eq!(reparsed, date);
        }

        #[test]
        fn clock_skew_always_fails_closed(
            verified_days in 10_000_i64..=40_000_i64,
            skew_back in 1_i64..=9_999_i64,
            cycle in 1_u16..=3650_u16,
        ) {
            let verified = IsoDateUtc::from_epoch_days(verified_days).unwrap();
            let today = IsoDateUtc::from_epoch_days(verified_days - skew_back).unwrap();
            let status = evaluate_ttl(today, verified, cycle);
            prop_assert_eq!(
                status,
                TtlStatus::ClockSkewSuspected {
                    future_delta_days: u32::try_from(skew_back).unwrap()
                }
            );
            prop_assert!(!status.is_eligible_for_rag());
        }

        #[test]
        fn ttl_monotonic_freshness_boundary(
            verified_days in 10_000_i64..=40_000_i64,
            age in 0_i64..=4_000_i64,
            cycle in 1_u16..=3650_u16,
        ) {
            let verified = IsoDateUtc::from_epoch_days(verified_days).unwrap();
            let today = IsoDateUtc::from_epoch_days(verified_days + age).unwrap();
            let status = evaluate_ttl(today, verified, cycle);
            let is_fresh = age <= i64::from(cycle);
            prop_assert_eq!(status.is_eligible_for_rag(), is_fresh);
        }
    }
}
