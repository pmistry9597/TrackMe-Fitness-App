use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, Utc, Weekday};

pub fn begin_week_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    last_sunday_from(instant).and_time(NaiveTime::MIN).and_utc()
}

pub fn end_week_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    (next_saturday_from(instant) + TimeDelta::days(1)).and_time(NaiveTime::MIN).and_utc() - TimeDelta::minutes(1)
}

fn last_sunday_from(instant: &DateTime<Utc>) -> NaiveDate {
    instant.date_naive().iter_days().rev().find(|d| d.weekday() == Weekday::Sun).unwrap()
}

fn next_saturday_from(instant: &DateTime<Utc>) -> NaiveDate {
    instant.date_naive().iter_days().find(|d| d.weekday() == Weekday::Sat).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_begin_week_datetime_from() {
        let instant = DateTime::parse_from_rfc3339("2026-07-07T02:31:00Z").unwrap().into();

        let expected = DateTime::parse_from_rfc3339("2026-07-05T00:00:00Z")
                .unwrap();
        
        let result = begin_week_datetime_from(&instant);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_end_week_datetime_from() {
        let instant = DateTime::parse_from_rfc3339("2026-07-07T02:31:00Z").unwrap().into();

        let expected = DateTime::parse_from_rfc3339("2026-07-11T23:59:00Z")
                .unwrap();
        
        let result = end_week_datetime_from(&instant);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_last_sunday() {
        let instant = DateTime::parse_from_rfc3339("2026-07-07T02:31:00Z").unwrap().into();

        let expected = DateTime::parse_from_rfc3339("2026-07-05T02:31:00Z")
                .unwrap().date_naive();
        
        let result = last_sunday_from(&instant);
        assert_eq!(result, expected);
    }

    #[test]
    fn test_next_saturday() {
        let instant = DateTime::parse_from_rfc3339("2026-07-07T02:31:00Z").unwrap().into();

        let expected = DateTime::parse_from_rfc3339("2026-07-11T02:31:00Z")
                .unwrap().date_naive();
        
        let result = next_saturday_from(&instant);
        assert_eq!(result, expected);
    }
}