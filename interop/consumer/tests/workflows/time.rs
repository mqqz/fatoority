//! An application that has its own date library, and the certificate that ends soon.
use crate::support::{Result, device};
use fatoora_core::Timestamp;
use fatoora_core::certificate::Certificate;
use fatoora_core::invoice::InvoiceDate;
use std::time::{Duration, SystemTime};

#[test]
fn times_and_dates_of_other_libraries_convert() -> Result<()> {
    let text = "2026-02-28T21:30:00.123456789Z";
    let expected: Timestamp = text.parse()?;

    let date_time: chrono::DateTime<chrono::FixedOffset> = text.parse()?;
    let time = Timestamp::try_from(SystemTime::from(date_time))?;
    assert_eq!(
        chrono::DateTime::<chrono::Utc>::from(SystemTime::from(time)),
        date_time
    );
    let date = InvoiceDate::parse(date_time.date_naive().to_string())?;
    assert_eq!((time, date.as_str()), (expected, "2026-02-28"));

    let date_time =
        time::OffsetDateTime::UNIX_EPOCH + time::Duration::new(1_772_314_200, 123_456_789);
    let time = Timestamp::try_from(SystemTime::from(date_time))?;
    assert_eq!(
        time::OffsetDateTime::from(SystemTime::from(time)),
        date_time
    );
    let date = InvoiceDate::parse(date_time.date().to_string())?;
    assert_eq!((time, date.as_str()), (expected, "2026-02-28"));

    let date_time: jiff::Timestamp = text.parse()?;
    let time = Timestamp::try_from(SystemTime::try_from(date_time)?)?;
    assert_eq!(
        jiff::Timestamp::try_from(SystemTime::from(time))?,
        date_time
    );
    let date = InvoiceDate::parse(
        date_time
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date()
            .to_string(),
    )?;
    assert_eq!((time, date.as_str()), (expected, "2026-02-28"));
    Ok(())
}

fn expires_within(certificate: &Certificate, days: u64) -> bool {
    let limit = SystemTime::now() + Duration::from_secs(days * 24 * 60 * 60);
    SystemTime::from(certificate.not_after()) < limit
}

#[test]
fn an_application_can_warn_before_a_certificate_ends() {
    // Valid for an hour.
    let certificate = device().signer.certificate().clone();
    assert!(expires_within(&certificate, 30));
    assert!(!expires_within(&certificate, 0));
}
