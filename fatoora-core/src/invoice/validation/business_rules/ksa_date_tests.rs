use super::{
    FailureKind, Limits,
    ksa_dates::KsaDateCheck as K,
    xml::{CAC, CBC, UBL, XmlView},
};
fn run(check: K, body: &str, now: &str) -> Result<Vec<bool>, FailureKind> {
    let xml = XmlView::parse(
        &format!("<Invoice xmlns='{UBL}' xmlns:cac='{CAC}' xmlns:cbc='{CBC}'>{body}</Invoice>"),
        &Limits::default(),
    )
    .unwrap();
    let now = now.parse().unwrap();
    check
        .contexts(&xml)
        .into_iter()
        .map(|n| check.passes(&xml, n, now, 4096))
        .collect()
}
const NOW: &str = "2026-09-23T10:00:00+03:00";
#[test]
fn simplified_deadline_uses_exact_seconds_fraction_and_implicit_timezone() {
    for (time, expected) in [
        ("10:00:00", true),
        ("09:59:59.999999999999", false),
        ("10:00:00.000000000001", true),
        ("07:00:00Z", true),
        ("09:59:59Z", true),
        ("06:59:59.999999999999Z", false),
    ] {
        let body = format!(
            "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>2026-09-22</cbc:IssueDate><cbc:IssueTime>{time}</cbc:IssueTime>"
        );
        assert_eq!(
            run(K::SubmissionDeadline, &body, NOW),
            Ok(vec![expected]),
            "{time}"
        );
    }
    assert_eq!(
        run(
            K::SubmissionDeadline,
            "<cbc:InvoiceTypeCode name='0100000'/><cbc:IssueDate>bad</cbc:IssueDate><cbc:IssueTime>bad</cbc:IssueTime>",
            NOW
        ),
        Ok(vec![true])
    );
    assert_eq!(
        run(
            K::SubmissionDeadline,
            "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>bad</cbc:IssueDate><cbc:IssueTime>bad</cbc:IssueTime>",
            NOW
        ),
        Err(FailureKind::InvalidDateTime)
    );
    assert_eq!(
        run(
            K::SubmissionDeadline,
            "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>2026-09-21</cbc:IssueDate><cbc:IssueTime>24:00:00</cbc:IssueTime>",
            NOW
        ),
        Ok(vec![false])
    );
}
#[test]
fn root_issue_time_is_stricter_than_prepayment_time_castability() {
    for (time, root, prepaid) in [
        ("09:15:00", true, true),
        ("09:15:00Z", true, true),
        ("09:15:00+03:00", false, true),
        ("09:15:00.123456789123", false, true),
        ("24:00:00", false, true),
        ("24:00:00.000", false, true),
        ("24:00:00.001", false, false),
        ("24:00:00.000000000999", false, true),
        ("24:00:00.0000000011", false, false),
        ("09:15:60", false, false),
        ("09:15:00+14:01", false, true),
        ("09:15:00+15:00", false, false),
        ("09:15:00-14:00", false, true),
        (" 09:15:00 ", false, true),
        ("09:15:00.", false, false),
        ("", false, false),
    ] {
        assert_eq!(
            run(
                K::IssueTime,
                &format!("<cbc:IssueTime>{time}</cbc:IssueTime>"),
                NOW
            ),
            Ok(vec![root]),
            "{time}"
        );
        assert_eq!(
            run(
                K::PrepaymentTime,
                &format!(
                    "<cac:InvoiceLine><cac:DocumentReference><cbc:IssueTime>{time}</cbc:IssueTime></cac:DocumentReference></cac:InvoiceLine>"
                ),
                NOW
            ),
            Ok(vec![prepaid]),
            "{time}"
        );
    }
}
#[test]
fn future_dates_compare_timezone_adjusted_midnights_and_castable_guard() {
    for (date, expected) in [
        ("2026-09-23", true),
        ("2026-09-24", false),
        ("2026-09-23Z", false),
        ("2026-09-23+04:00", true),
        ("2026-09-22-14:00", true),
        ("bad", true),
        ("2100-02-29", true),
        (" 2026-09-23 ", true),
    ] {
        assert_eq!(
            run(
                K::FutureIssueDate,
                &format!("<cbc:IssueDate>{date}</cbc:IssueDate>"),
                NOW
            ),
            Ok(vec![expected]),
            "{date}"
        );
    }
    assert_eq!(
        run(
            K::FutureIssueDate,
            "<cbc:IssueDate>1000000-01-01</cbc:IssueDate>",
            NOW
        ),
        Err(FailureKind::Limit("date year"))
    );
}
#[test]
fn date_format_retains_source_leap_year_regex_and_raw_whitespace() {
    for (date, expected) in [
        ("2000-02-29", true),
        ("2100-02-29", true),
        ("2023-02-29", false),
        ("2024-04-31", false),
        ("1999-01-01", false),
        ("9999-12-31", true),
        ("2024-01-01Z", false),
        (" 2024-01-01", false),
        ("2024-01-01", true),
    ] {
        assert_eq!(
            run(
                K::DateFormat,
                &format!("<cbc:IssueDate>{date}</cbc:IssueDate>"),
                NOW
            ),
            Ok(vec![expected]),
            "{date}"
        );
    }
}
#[test]
fn delivery_order_checks_only_source_calendar_range() {
    for (start, end, expected) in [
        ("2024-02-10", "2024-02-10", true),
        ("2024-02-11", "2024-02-10", false),
        ("2100-02-11", "2100-02-10", true),
        ("1900-02-29", "1900-02-28", true),
        ("2000-02-29", "2000-02-28", false),
        (" 2024-02-11 ", "2024-02-10", true),
    ] {
        assert_eq!(
            run(
                K::DeliveryOrder,
                &format!(
                    "<cac:Delivery><cbc:ActualDeliveryDate>{start}</cbc:ActualDeliveryDate><cbc:LatestDeliveryDate>{end}</cbc:LatestDeliveryDate></cac:Delivery>"
                ),
                NOW
            ),
            Ok(vec![expected])
        );
    }
    assert_eq!(
        run(
            K::DeliveryOrder,
            "<cac:Delivery><cbc:ActualDeliveryDate>2024-02-11</cbc:ActualDeliveryDate><cbc:ActualDeliveryDate>2024-02-11</cbc:ActualDeliveryDate><cbc:LatestDeliveryDate>2024-02-10</cbc:LatestDeliveryDate></cac:Delivery>",
            NOW
        ),
        Err(FailureKind::Cardinality)
    );
}

#[test]
fn date_guards_precede_singleton_casts_and_calendar_years_are_astronomical() {
    assert_eq!(
        run(
            K::SubmissionDeadline,
            "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>bad</cbc:IssueDate><cbc:IssueDate>bad</cbc:IssueDate>",
            NOW
        ),
        Ok(vec![true])
    );
    assert_eq!(
        run(K::IssueTime, "<cbc:IssueTime/><cbc:IssueTime/>", NOW),
        Ok(vec![false])
    );
    for date in ["0000-02-29", "-0000-02-29", "-0004-02-29"] {
        assert_eq!(
            run(
                K::SubmissionDeadline,
                &format!(
                    "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>{date}</cbc:IssueDate><cbc:IssueTime>00:00:00</cbc:IssueTime>"
                ),
                NOW
            ),
            Ok(vec![false])
        );
    }
    assert_eq!(
        run(
            K::SubmissionDeadline,
            "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>-0001-02-29</cbc:IssueDate><cbc:IssueTime>00:00:00</cbc:IssueTime>",
            NOW
        ),
        Err(FailureKind::InvalidDateTime)
    );
}

fn deadline(date: &str, time: &str, now: &str) -> Result<bool, FailureKind> {
    let body = format!(
        "<cbc:InvoiceTypeCode name='0200000'/><cbc:IssueDate>{date}</cbc:IssueDate><cbc:IssueTime>{time}</cbc:IssueTime>"
    );
    run(K::SubmissionDeadline, &body, now).map(|results| results[0])
}

#[test]
fn the_deadline_is_exact_at_the_limits_of_the_calendar() {
    let invalid = Err(FailureKind::InvalidDateTime);
    let limit = Err(FailureKind::Limit("date year"));
    for (date, time, now, expected) in [
        // 24:00:00 is the next day, also at the end of a month, of February and of a year.
        (
            "2026-02-28",
            "24:00:00",
            "2026-03-02T00:00:00+03:00",
            Ok(true),
        ),
        (
            "2026-02-28",
            "24:00:00",
            "2026-03-02T00:00:00.000000001+03:00",
            Ok(false),
        ),
        (
            "2024-02-28",
            "24:00:00",
            "2024-03-01T00:00:00+03:00",
            Ok(true),
        ),
        (
            "2024-02-28",
            "24:00:00",
            "2024-03-01T00:00:01+03:00",
            Ok(false),
        ),
        (
            "2025-12-31",
            "24:00:00Z",
            "2026-01-02T03:00:00+03:00",
            Ok(true),
        ),
        (
            "2025-12-31",
            "24:00:00Z",
            "2026-01-02T03:00:01+03:00",
            Ok(false),
        ),
        // The fractions of both sides count.
        (
            "2026-09-22",
            "10:00:00.5",
            "2026-09-23T10:00:00.500+03:00",
            Ok(true),
        ),
        (
            "2026-09-22",
            "10:00:00.499999999",
            "2026-09-23T10:00:00.500+03:00",
            Ok(false),
        ),
        (
            "1969-12-31",
            "10:00:00.5",
            "1970-01-01T10:00:00.500+03:00",
            Ok(true),
        ),
        (
            "1969-12-31",
            "10:00:00.4",
            "1970-01-01T10:00:00.500+03:00",
            Ok(false),
        ),
        // Offsets.
        ("2026-09-22", "21:59:00+14:59", NOW, Ok(true)),
        ("2026-09-22", "21:58:59+14:59", NOW, Ok(false)),
        ("2026-09-21", "16:01:00-14:59", NOW, Ok(true)),
        ("2026-09-21", "16:00:59-14:59", NOW, Ok(false)),
        ("2026-09-22", "10:00:00+15:00", NOW, invalid.clone()),
        ("2026-09-22", "10:00:00+03:60", NOW, invalid.clone()),
        ("2026-09-22Z", "10:00:00", NOW, invalid.clone()),
        // In the last three hours of the year 9999, now is in UTC.
        ("9999-12-30", "21:00:00", "9999-12-31T21:00:00Z", Ok(true)),
        ("9999-12-30", "20:59:59", "9999-12-31T21:00:00Z", Ok(false)),
        (
            "9999-12-30",
            "23:59:59",
            "9999-12-31T23:59:59+03:00",
            Ok(true),
        ),
        (
            "9999-12-30",
            "23:59:58",
            "9999-12-31T23:59:59+03:00",
            Ok(false),
        ),
        // The first moment of `Timestamp`, in the year 0.
        (
            "-0001-12-31",
            "03:00:00",
            "0000-01-01T03:00:00+03:00",
            Ok(true),
        ),
        (
            "-0001-12-31",
            "02:59:59",
            "0000-01-01T03:00:00+03:00",
            Ok(false),
        ),
        // Years that no invoice of this library has are still compared, as in the SDK.
        ("10000-01-01", "00:00:00", NOW, Ok(true)),
        ("9999-12-31", "24:00:00", NOW, Ok(true)),
        ("262142-12-31", "23:59:59", NOW, Ok(true)),
        ("262142-12-31", "24:00:00", NOW, Ok(true)),
        ("262143-01-01", "00:00:00", NOW, Ok(true)),
        ("-262143-01-01", "00:00:00", NOW, Ok(false)),
        ("-262144-12-31", "00:00:00", NOW, Ok(false)),
        ("999999-12-31", "24:00:00", NOW, Ok(true)),
        ("-999999-01-01", "00:00:00", NOW, Ok(false)),
        ("1000000-01-01", "00:00:00", NOW, limit),
        // Not a date.
        ("02026-09-23", "10:00:00", NOW, invalid.clone()),
        ("2026-00-01", "10:00:00", NOW, invalid.clone()),
        ("2026-13-01", "10:00:00", NOW, invalid.clone()),
        ("2026-09-00", "10:00:00", NOW, invalid.clone()),
        ("2026-09-31", "10:00:00", NOW, invalid.clone()),
        ("2026-12-32", "10:00:00", NOW, invalid.clone()),
        ("1900-02-29", "10:00:00", NOW, invalid.clone()),
        ("10100-02-29", "10:00:00", NOW, invalid),
        ("10000-02-29", "10:00:00", NOW, Ok(true)),
        ("2000-02-29", "10:00:00", NOW, Ok(false)),
    ] {
        assert_eq!(
            deadline(date, time, now),
            expected,
            "{date}T{time} at {now}"
        );
    }
}

#[test]
fn today_is_the_day_in_riyadh_at_its_limits() {
    for (date, now, expected) in [
        ("2026-09-23", "2026-09-22T23:59:59.999999999+03:00", false),
        ("2026-09-23", "2026-09-23T00:00:00+03:00", true),
        ("2026-09-24", "2026-09-23T23:59:59.999999999+03:00", false),
        ("2026-03-01", "2026-03-01T00:00:00+03:00", true),
        // Midnight in another zone.
        ("2026-09-23+03:00", NOW, true),
        ("2026-09-23+02:59", NOW, false),
        ("2026-09-23+14:59", NOW, true),
        ("2026-09-22-14:59", NOW, true),
        ("2026-09-24+14:59", NOW, false),
        // Before 1970.
        ("1969-12-31", "1969-12-31T00:00:00+03:00", true),
        ("1970-01-01", "1969-12-31T23:59:59.500+03:00", false),
        // The first and the last day of `Timestamp`. Its last three hours are in UTC.
        ("0000-01-01", "0000-01-01T03:00:00+03:00", true),
        ("0000-01-02", "0000-01-01T03:00:00+03:00", false),
        ("-0001-12-31", "0000-01-01T03:00:00+03:00", true),
        ("9999-12-31", "9999-12-31T20:59:59+03:00", true),
        ("9999-12-31", "9999-12-31T21:00:00Z", true),
        ("9999-12-31-01:00", "9999-12-31T21:00:00Z", false),
        ("10000-01-01", "9999-12-31T21:00:00Z", false),
        ("10000-01-01", NOW, false),
        ("262142-12-31", NOW, false),
        ("-262143-01-01", NOW, true),
    ] {
        assert_eq!(
            run(
                K::FutureIssueDate,
                &format!("<cbc:IssueDate>{date}</cbc:IssueDate>"),
                now
            ),
            Ok(vec![expected]),
            "{date} at {now}"
        );
    }
}

#[test]
fn delivery_dates_are_compared_in_the_years_1800_to_2099() {
    for (start, end, expected) in [
        ("1800-01-02", "1800-01-01", false),
        ("1800-01-01", "1799-12-31", true),
        ("2099-12-31", "2099-12-30", false),
        ("2100-01-01", "2099-12-31", true),
        ("2024-03-01", "2024-02-29", false),
        ("2024-02-29", "2024-03-01", true),
        ("2023-02-29", "2023-02-28", true),
        ("2024-12-31", "2025-01-01", true),
        ("2025-01-01", "2024-12-31", false),
    ] {
        assert_eq!(
            run(
                K::DeliveryOrder,
                &format!(
                    "<cac:Delivery><cbc:ActualDeliveryDate>{start}</cbc:ActualDeliveryDate><cbc:LatestDeliveryDate>{end}</cbc:LatestDeliveryDate></cac:Delivery>"
                ),
                NOW
            ),
            Ok(vec![expected]),
            "{start} to {end}"
        );
    }
}
