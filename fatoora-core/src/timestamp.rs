//! The time type of the public API. The date library behind it stays inside the crate.
use crate::invoice::InvoiceError;
use chrono::{DateTime, Datelike, FixedOffset, SecondsFormat, Utc};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{fmt, str::FromStr};

/// An exact moment, with nanoseconds, in the years 0 to 9999 (UTC).
///
/// It has no time zone: two values are equal if they are the same moment. As text it is
/// RFC 3339 in Riyadh time, and [`to_utc_string`](Self::to_utc_string) gives UTC.
///
/// For the time that an invoice states, there is
/// [`IssueTimestamp`](crate::invoice::IssueTimestamp), and a `Timestamp` converts to it.
///
/// ```
/// use fatoora_core::Timestamp;
/// use fatoora_core::invoice::IssueTimestamp;
///
/// let time: Timestamp = "2026-02-28T21:30:00.5Z".parse()?;
/// assert_eq!(time, "2026-03-01T00:30:00.5+03:00".parse()?);
/// assert_eq!(time.to_string(), "2026-03-01T00:30:00.500+03:00");
/// assert_eq!(time.to_utc_string(), "2026-02-28T21:30:00.500Z");
///
/// let issued: IssueTimestamp = time.into(); // whole seconds, in Riyadh time
/// assert_eq!(issued.to_string(), "2026-03-01T00:30:00+03:00");
/// # Ok::<(), fatoora_core::invoice::InvoiceError>(())
/// ```
///
/// # Other date libraries
/// Convert through [`SystemTime`]:
/// ```
/// use fatoora_core::Timestamp;
/// use std::time::SystemTime;
///
/// # let date_time = SystemTime::now();
/// // A `chrono::DateTime` or a `time::OffsetDateTime`:
/// let time = Timestamp::try_from(SystemTime::from(date_time))?;
/// # let _ = time;
/// // A `jiff::Timestamp`:
/// let time = Timestamp::try_from(SystemTime::try_from(date_time)?)?;
/// # let _ = time; Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Calculating
/// `SystemTime` also adds and subtracts. This tells whether a certificate expires within
/// 30 days:
/// ```
/// use fatoora_core::certificate::Certificate;
/// use std::time::{Duration, SystemTime};
///
/// fn expires_soon(certificate: &Certificate) -> bool {
///     let in_30_days = SystemTime::now() + Duration::from_secs(30 * 24 * 60 * 60);
///     SystemTime::from(certificate.not_after()) < in_30_days
/// }
/// ```
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    /// The current time of the system clock.
    ///
    /// Not available on WebAssembly, which has no clock: the host passes the time there.
    ///
    /// # Panics
    /// Panics if the system clock is not in the years 0 to 9999.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn now() -> Self {
        SystemTime::now()
            .try_into()
            .expect("the system clock is in the years 0 to 9999")
    }

    /// Parses an RFC 3339 time, such as `2026-03-01T00:30:00+03:00` or
    /// `2026-02-28T21:30:00.5Z`.
    ///
    /// The seconds and the offset are required, and every offset is accepted. A space can
    /// replace the `T`. Digits after the nanoseconds are dropped. A leap second (`23:59:60`) is
    /// an error, because `SystemTime` and an invoice cannot state it.
    ///
    /// # Errors
    /// Returns [`InvoiceError::InvalidTimestamp`] if the text is not such a time, or its year
    /// in UTC is not 0 to 9999.
    pub fn parse(value: &str) -> Result<Self, InvoiceError> {
        // chrono also reads U+2212 as the sign of an offset.
        value
            .is_ascii()
            .then(|| DateTime::parse_from_rfc3339(value).ok())
            .flatten()
            .and_then(|time| Self::new(time.to_utc()))
            .ok_or_else(|| InvoiceError::InvalidTimestamp(value.to_owned()))
    }

    /// Formats as RFC 3339 in UTC, such as `2026-02-28T21:30:00Z`.
    pub fn to_utc_string(self) -> String {
        self.0.to_rfc3339_opts(SecondsFormat::AutoSi, true)
    }

    /// Every value is made here.
    fn new(time: DateTime<Utc>) -> Option<Self> {
        // chrono keeps a leap second as more than 999,999,999 nanoseconds.
        let leap_second = time.timestamp_subsec_nanos() >= 1_000_000_000;
        ((0..=9999).contains(&time.year()) && !leap_second).then_some(Self(time))
    }

    pub(crate) fn from_unix(seconds: i64, nanoseconds: u32) -> Option<Self> {
        DateTime::from_timestamp(seconds, nanoseconds).and_then(Self::new)
    }

    /// Exactly `YYYY-MM-DDTHH:MM:SS`, without the other forms of RFC 3339, at `offset`.
    pub(crate) fn from_clock(clock: &str, offset: &str) -> Option<Self> {
        let exact = clock.len() == 19 && clock.as_bytes()[10] == b'T';
        exact
            .then(|| Self::parse(&format!("{clock}{offset}")).ok())
            .flatten()
    }

    /// Exactly `YYYY-MM-DD` and `HH:MM:SS`, as an invoice has them. `24:00:00` is the end of
    /// the day.
    pub(crate) fn from_date_and_time(date: &str, time: &str, offset: &str) -> Option<Self> {
        if time == "24:00:00" {
            let start = Self::from_date_and_time(date, "00:00:00", offset)?;
            return Self::from_unix(start.0.timestamp() + 24 * 60 * 60, 0);
        }
        (date.len() == 10)
            .then(|| Self::from_clock(&format!("{date}T{time}"), offset))
            .flatten()
    }

    #[cfg(test)]
    pub(crate) fn plus_millis(self, milliseconds: i64) -> Self {
        Self::new(self.0 + chrono::Duration::milliseconds(milliseconds)).unwrap()
    }

    /// Without the fraction of a second, which an invoice does not state.
    pub(crate) fn whole_seconds(self) -> Self {
        Self::from_unix(self.0.timestamp(), 0).expect("the same second is in range")
    }

    /// The clock in Riyadh. In the last three hours of 9999, when the year in Riyadh does not
    /// have the four digits of RFC 3339, it is in UTC.
    pub(crate) fn in_riyadh(self) -> DateTime<FixedOffset> {
        let riyadh = FixedOffset::east_opt(3 * 3600).expect("valid offset");
        let local = self.0.with_timezone(&riyadh);
        if local.year() > 9999 {
            self.0.fixed_offset()
        } else {
            local
        }
    }
}

/// RFC 3339 in Riyadh time, such as `2026-03-01T00:30:00+03:00`, with a fraction of 3, 6 or 9
/// digits if there is one. The last three hours of the year 9999 are in UTC, because they are
/// in the year 10000 in Riyadh.
impl fmt::Display for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            &self
                .in_riyadh()
                .to_rfc3339_opts(SecondsFormat::AutoSi, true),
        )
    }
}

impl fmt::Debug for Timestamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Timestamp {
    type Err = InvoiceError;
    fn from_str(value: &str) -> Result<Self, InvoiceError> {
        Self::parse(value)
    }
}

impl TryFrom<SystemTime> for Timestamp {
    type Error = InvoiceError;

    /// # Errors
    /// Returns [`InvoiceError::InvalidTimestamp`] if the year is not 0 to 9999.
    fn try_from(time: SystemTime) -> Result<Self, InvoiceError> {
        const SECOND: i128 = 1_000_000_000;
        let nanoseconds = match time.duration_since(UNIX_EPOCH) {
            Ok(after) => after.as_nanos() as i128,
            Err(before) => -(before.duration().as_nanos() as i128),
        };
        i64::try_from(nanoseconds.div_euclid(SECOND))
            .ok()
            .and_then(|seconds| Self::from_unix(seconds, nanoseconds.rem_euclid(SECOND) as u32))
            .ok_or_else(|| {
                InvoiceError::InvalidTimestamp("a system time outside the years 0 to 9999".into())
            })
    }
}

impl From<Timestamp> for SystemTime {
    /// On Windows, a `SystemTime` has steps of 100 ns, so the last two digits are dropped.
    ///
    /// # Panics
    /// Panics if the platform's `SystemTime` cannot hold the moment: before 1970 on WebAssembly,
    /// and possibly before 1601 on Windows.
    fn from(time: Timestamp) -> Self {
        let seconds = Duration::from_secs(time.0.timestamp().unsigned_abs());
        let whole = if time.0.timestamp() < 0 {
            UNIX_EPOCH - seconds
        } else {
            UNIX_EPOCH + seconds
        };
        whole + Duration::from_nanos(time.0.timestamp_subsec_nanos().into())
    }
}

/// Text, as [`Display`](fmt::Display) gives it.
impl Serialize for Timestamp {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

/// Text, as [`Timestamp::parse`] reads it.
impl<'de> Deserialize<'de> for Timestamp {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = std::borrow::Cow::<str>::deserialize(deserializer)?;
        Self::parse(&value).map_err(serde::de::Error::custom)
    }
}
