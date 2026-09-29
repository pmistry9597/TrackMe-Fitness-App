use chrono::{DateTime, NaiveTime, TimeDelta, Utc};

pub fn begin_day_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    let naive_date = instant.date_naive();

    naive_date.and_time(NaiveTime::MIN).and_utc()
}

pub fn end_day_datetime_from(instant: &DateTime<Utc>) -> DateTime<Utc> {
    let naive_date = instant.date_naive();
    let next_day = naive_date.succ_opt().expect("Can not get next day");

    next_day.and_time(NaiveTime::MIN).and_utc() - TimeDelta::minutes(1)
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::*;

    #[test]
    fn test_begin_day_datetime_from() {
        let date = NaiveDate::from_ymd_opt(2026, 7, 21).unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let expected = NaiveDate::from_ymd_opt(2026, 7, 21)
            .unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let result = begin_day_datetime_from(&date);
        assert_eq!(expected, result);
    }

    #[test]
    fn test_end_day_datetime_from() {
        let date = NaiveDate::from_ymd_opt(2026, 2, 11).unwrap()
            .and_time(NaiveTime::MIN)
            .and_utc();

        let expected: DateTime<Utc> = DateTime::parse_from_rfc3339("2026-02-11T23:59:00Z")
                .unwrap()
                .into();

        let result = end_day_datetime_from(&date);
        assert_eq!(expected, result);
    }
}