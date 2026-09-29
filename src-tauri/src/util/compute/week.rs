use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, TimeDelta, Utc, Weekday};

// Iterate over days of the week starting with Sunday
pub fn week_day_iterator() -> impl Iterator<Item = Weekday> {
    WeekDayIterator(Some(Weekday::Sun))
}
struct WeekDayIterator(Option<Weekday>);
impl Iterator for WeekDayIterator {
    type Item = Weekday;

    fn next(&mut self) -> Option<Self::Item> {
        let Self(weekday) = self;

        if let Some(weekday_inner) = weekday {
            let curr = weekday_inner.clone();
            *weekday = if curr == Weekday::Sat {
                        None
                    } else {
                        Some(weekday_inner.succ())
                    };
            Some(curr)
        } else {
            None
        }
    }
}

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
    fn test_week_day_iterator() {
        let iterator = week_day_iterator();
        
        let expected_count = 7;
        let expected_last_day = Weekday::Sat;
        let expected_first_day = Weekday::Sun;

        let collection: Vec<Weekday> = iterator.collect();
        assert_eq!(expected_count, collection.len());
        assert_eq!(expected_first_day, collection.first().unwrap().clone());
        assert_eq!(expected_last_day, collection.last().unwrap().clone());
    }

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