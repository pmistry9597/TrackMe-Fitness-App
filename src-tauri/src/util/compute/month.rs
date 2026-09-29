use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, Utc};

pub fn begin_month_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    let date = instant.date_naive();
    date.with_day(1).expect("Invalid beginning of month")
        .and_time(NaiveTime::MIN)
        .and_utc()
}

pub fn end_month_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    let date = instant.date_naive();
    // let start_of_current = date.with_day(1).expect("Cannot get first of month??");
    
    // Get next month but cover end of year case
    let (next_year, next_month) = if date.month() == 12 {
        (date.year() + 1, 1)
    } else {
        (date.year(), date.month() + 1)
    };
    
    // Subtract 1 day from the 1st of the next month
    let start_of_next = NaiveDate::from_ymd_opt(next_year, next_month, 1).expect("Could not get first of next month?");
    start_of_next.and_time(NaiveTime::MIN).and_utc() - TimeDelta::minutes(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_begin_month_datetime_from() {
        let date = NaiveDate::from_ymd_opt(2026, 7, 21).unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let expected = NaiveDate::from_ymd_opt(2026, 7, 1)
            .unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let result = begin_month_datetime_from(&date);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_end_month_datetime_from() {
        let date = NaiveDate::from_ymd_opt(2026, 2, 11).unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let expected: DateTime<Utc> = DateTime::parse_from_rfc3339("2026-02-28T23:59:00Z")
                .unwrap()
                .into();

        let result = end_month_datetime_from(&date);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_end_month_datetime_from_end_of_year() {
        let date = NaiveDate::from_ymd_opt(2025, 12, 29).unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let expected: DateTime<Utc> = DateTime::parse_from_rfc3339("2025-12-31T23:59:00Z")
                .unwrap()
                .into();

        let result = end_month_datetime_from(&date);
        assert_eq!(expected, result);
    }
}