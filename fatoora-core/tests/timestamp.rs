//! What `Timestamp` reads, writes and compares. These results do not depend on the date library
//! inside the crate. A comment marks where such libraries differ.
use fatoora_core::Timestamp;
use fatoora_core::invoice::validation::{Validator, ZatcaValidationOptions, ZatcaValidationReport};
use fatoora_core::invoice::{InvoiceDate, InvoiceError, InvoiceTime, IssueTimestamp};
use std::collections::HashSet;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn at(text: &str) -> Timestamp {
    text.parse().unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn rfc_3339_text_is_read_and_written() {
    for (text, riyadh, utc) in [
        // Offsets.
        (
            "2026-02-28T21:30:00Z",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-03-01T00:30:00+03:00",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-02-28T16:30:00-05:00",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-03-01T21:29:00+23:59",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-02-27T21:31:00-23:59",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        // RFC 3339: the time in UTC is known, the local offset is not.
        (
            "2026-02-28T21:30:00-00:00",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        // Lower case, and a space instead of the `T`, which RFC 3339 allows.
        (
            "2026-02-28t21:30:00z",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-02-28 21:30:00Z",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        // Fractions are written with 3, 6 or 9 digits, as saved reports have them. The `time`
        // crate would write `.5`.
        (
            "2026-02-28T21:30:00.5Z",
            "2026-03-01T00:30:00.500+03:00",
            "2026-02-28T21:30:00.500Z",
        ),
        (
            "2026-02-28T21:30:00.000Z",
            "2026-03-01T00:30:00+03:00",
            "2026-02-28T21:30:00Z",
        ),
        (
            "2026-02-28T21:30:00.0001Z",
            "2026-03-01T00:30:00.000100+03:00",
            "2026-02-28T21:30:00.000100Z",
        ),
        (
            "2026-02-28T21:30:00.123456789Z",
            "2026-03-01T00:30:00.123456789+03:00",
            "2026-02-28T21:30:00.123456789Z",
        ),
        // Digits after the nanoseconds are dropped, not rounded.
        (
            "2026-02-28T21:30:00.1234567899Z",
            "2026-03-01T00:30:00.123456789+03:00",
            "2026-02-28T21:30:00.123456789Z",
        ),
        (
            "2026-02-28T21:30:00.99999999999999999999Z",
            "2026-03-01T00:30:00.999999999+03:00",
            "2026-02-28T21:30:00.999999999Z",
        ),
        // Leap years.
        (
            "2024-02-29T12:00:00Z",
            "2024-02-29T15:00:00+03:00",
            "2024-02-29T12:00:00Z",
        ),
        (
            "2000-02-29T12:00:00Z",
            "2000-02-29T15:00:00+03:00",
            "2000-02-29T12:00:00Z",
        ),
        (
            "0000-02-29T12:00:00Z",
            "0000-02-29T15:00:00+03:00",
            "0000-02-29T12:00:00Z",
        ),
        // The limits. The last three hours are in the year 10000 in Riyadh.
        (
            "0000-01-01T00:00:00Z",
            "0000-01-01T03:00:00+03:00",
            "0000-01-01T00:00:00Z",
        ),
        (
            "9999-12-31T23:59:59+03:00",
            "9999-12-31T23:59:59+03:00",
            "9999-12-31T20:59:59Z",
        ),
        (
            "9999-12-31T21:00:00Z",
            "9999-12-31T21:00:00Z",
            "9999-12-31T21:00:00Z",
        ),
        (
            "9999-12-31T23:59:59.999999999Z",
            "9999-12-31T23:59:59.999999999Z",
            "9999-12-31T23:59:59.999999999Z",
        ),
    ] {
        let time = at(text);
        assert_eq!(time.to_string(), riyadh, "{text}");
        assert_eq!(format!("{time:?}"), riyadh);
        assert_eq!(time.to_utc_string(), utc, "{text}");
        assert_eq!(serde_json::to_value(time).unwrap(), riyadh);
        assert_eq!(
            serde_json::from_value::<Timestamp>(text.into()).unwrap(),
            time
        );
        assert_eq!((at(riyadh), at(utc)), (time, time));
    }
}

#[test]
fn other_text_is_an_error() {
    for text in [
        "",
        "yesterday",
        "2026-02-28",
        // No offset, or no seconds.
        "2026-02-28T21:30:00",
        "2026-02-28T21:30Z",
        // Other forms of ISO 8601, which `jiff` reads.
        "2026-02-28T21:30:00+0300",
        "2026-02-28T21:30:00+03",
        "20260228T213000Z",
        "2026-02-28T21:30:00Z[Asia/Riyadh]",
        "2026-02-28T21:30:00,5Z",
        // Not the format.
        "2026-02-28T21:30:00.Z",
        "2026-02-28T21:30:00 +03:00",
        "2026-02-28T21:30:00 UTC",
        "2026-2-28T21:30:00Z",
        "26-02-28T21:30:00Z",
        "+2026-02-28T21:30:00Z",
        " 2026-02-28T21:30:00Z",
        "2026-02-28T21:30:00Z ",
        // `time` takes any character here.
        "2026-02-28_21:30:00Z",
        // `chrono` takes U+2212 as a minus sign.
        "2026-02-28T21:30:00\u{2212}03:00",
        "٢٠٢٦-02-28T21:30:00Z",
        // Not a time.
        "2026-02-28T24:00:00Z",
        "2026-02-28T21:60:00Z",
        "2026-02-28T21:30:61Z",
        "2026-02-28T21:30:00+24:00",
        "2026-02-28T21:30:00+03:60",
        "2026-02-29T00:00:00Z",
        "1900-02-29T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-13-01T00:00:00Z",
        "2026-00-01T00:00:00Z",
        // `chrono` keeps a leap second in any minute. `time` changes one at the end of a day to
        // 23:59:59.999999999.
        "2016-12-31T23:59:60Z",
        "2017-01-01T02:59:60+03:00",
        "2026-02-28T21:30:60Z",
        // The year in UTC does not have four digits.
        "0000-01-01T00:00:00+00:01",
        "9999-12-31T23:59:00-00:01",
        "-0001-01-01T00:00:00Z",
        "10000-01-01T00:00:00Z",
        "+10000-01-01T00:00:00Z",
    ] {
        assert!(
            matches!(Timestamp::parse(text), Err(InvoiceError::InvalidTimestamp(value)) if value == text),
            "{text}"
        );
        assert!(
            serde_json::from_value::<Timestamp>(text.into()).is_err(),
            "{text}"
        );
    }
    assert!(serde_json::from_str::<Timestamp>("1772314200").is_err());
}

#[test]
fn moments_are_compared_and_not_text() {
    // By text, the first would come after the second.
    let times = [
        "0000-01-01T00:00:00Z",
        "1969-12-31T23:59:59.999999999Z",
        "2026-03-01T00:30:00+03:00",
        "2026-02-28T21:30:00.000000001Z",
        "2026-02-28T21:30:01-00:00",
        "9999-12-31T23:59:59Z",
    ]
    .map(at);
    assert!(times.is_sorted_by(|a, b| a < b), "{times:?}");

    let same = [
        "2026-03-01T00:30:00+03:00",
        "2026-02-28T21:30:00Z",
        "2026-02-28 16:30:00.0-05:00",
    ];
    assert_eq!(same.map(at).into_iter().collect::<HashSet<_>>().len(), 1);
}

#[test]
fn system_time_converts_both_ways() {
    for (text, time) in [
        ("1970-01-01T00:00:00Z", UNIX_EPOCH),
        (
            "2026-02-28T21:30:00.5Z",
            UNIX_EPOCH + Duration::from_millis(1_772_314_200_500),
        ),
        #[cfg(unix)]
        (
            "1969-12-31T23:59:58.250Z",
            UNIX_EPOCH - Duration::from_millis(1750),
        ),
        #[cfg(unix)]
        (
            "0000-01-01T00:00:00Z",
            UNIX_EPOCH - Duration::from_secs(62_167_219_200),
        ),
        #[cfg(unix)]
        (
            "9999-12-31T23:59:59.999999999Z",
            UNIX_EPOCH + Duration::new(253_402_300_799, 999_999_999),
        ),
    ] {
        assert_eq!(Timestamp::try_from(time).unwrap(), at(text));
        assert_eq!(SystemTime::from(at(text)), time, "{text}");
    }
    for time in [
        UNIX_EPOCH + Duration::from_secs(253_402_300_800),
        #[cfg(unix)]
        (UNIX_EPOCH - Duration::new(62_167_219_200, 1)),
        #[cfg(unix)]
        (UNIX_EPOCH + Duration::from_secs(i64::MAX as u64)),
    ] {
        let error = Timestamp::try_from(time).unwrap_err();
        assert!(
            matches!(error, InvoiceError::InvalidTimestamp(_)),
            "{error}"
        );
    }

    let before = SystemTime::now();
    let now = Timestamp::now();
    assert!(Timestamp::try_from(before).unwrap() <= now && now <= Timestamp::now());
}

#[test]
fn an_issue_time_is_in_riyadh_time_and_whole_seconds() {
    for (time, issued) in [
        (
            "2026-02-28T21:30:00.999999999Z",
            "2026-03-01T00:30:00+03:00",
        ),
        ("2026-02-28T16:30:00-05:00", "2026-03-01T00:30:00+03:00"),
        // Not rounded towards 1970.
        ("1969-12-31T20:59:58.9Z", "1969-12-31T23:59:58+03:00"),
        ("0000-01-01T00:00:00Z", "0000-01-01T03:00:00+03:00"),
        ("9999-12-31T20:59:59Z", "9999-12-31T23:59:59+03:00"),
        ("9999-12-31T21:00:00Z", "9999-12-31T21:00:00Z"),
    ] {
        let converted = IssueTimestamp::from(at(time));
        assert_eq!(converted.to_string(), issued);
        assert_eq!(converted.timestamp(), at(issued));
        assert_eq!(converted, issued.parse().unwrap());
    }
}

#[test]
fn an_invoice_date_is_the_date_in_riyadh() {
    for (time, date) in [
        ("2026-02-28T20:59:59.999Z", "2026-02-28"),
        ("2026-02-28T21:00:00Z", "2026-03-01"),
        ("9999-12-31T21:00:00Z", "9999-12-31"),
    ] {
        assert_eq!(InvoiceDate::from(at(time)).as_str(), date);
    }
}

/// The date types of `chrono`, `time` and `jiff` give this text.
#[test]
fn a_date_and_a_clock_have_one_form() {
    for date in ["2026-02-28", "2024-02-29", "0000-01-01", "9999-12-31"] {
        assert_eq!(
            InvoiceDate::parse(format!(" {date}\n")).unwrap().as_str(),
            date
        );
    }
    // `chrono` reads most of these.
    for date in [
        "2026-3-1",
        "+2026-03-01",
        "2026- 3-1",
        "2026-\n3-1",
        "2026-\u{a0}03-1",
        "26-3-1",
        "-1-3-1",
        "-001-03-01",
        "+262142-12-31",
        "10000-01-01",
        "2026-02-29",
        "2026/03/01",
        "",
    ] {
        assert!(
            matches!(InvoiceDate::parse(date), Err(InvoiceError::InvalidIssueDate(value)) if value == date),
            "{date:?}"
        );
    }
    for time in ["00:00:00", "23:59:59Z", "24:00:00", "24:00:00Z"] {
        assert_eq!(InvoiceTime::parse(time).unwrap().as_str(), time);
    }
    for time in [
        "12: 9:00",
        "9:00:00",
        "12:00",
        "12:00:60",
        "23:59:60Z",
        "24:00:01",
        "12:00:00.5",
        "12:00:00z",
        "12:00:00+03:00",
        "+1:00:00",
        "",
    ] {
        assert!(
            matches!(InvoiceTime::parse(time), Err(InvoiceError::InvalidTimestamp(value)) if value == time),
            "{time:?}"
        );
    }
}

#[test]
fn saved_options_and_reports_keep_their_text() {
    let json = r#"{"evaluated_at":"2026-09-23T12:00:00.500+03:00","previous_invoice_hash":null}"#;
    let options: ZatcaValidationOptions = serde_json::from_str(json).unwrap();
    assert_eq!(serde_json::to_string(&options).unwrap(), json);

    let error = Validator::new().validate_zatca("<", &options).unwrap_err();
    let json = serde_json::to_string(&error.report).unwrap();
    assert!(
        json.contains(r#""evaluated_at":"2026-09-23T12:00:00.500+03:00""#),
        "{json}"
    );
    let report: ZatcaValidationReport = serde_json::from_str(&json).unwrap();
    assert_eq!(report, *error.report);
    assert_eq!(serde_json::to_string(&report).unwrap(), json);
}
