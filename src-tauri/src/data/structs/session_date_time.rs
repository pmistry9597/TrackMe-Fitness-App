use std::ops::{RangeBounds};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, PartialOrd, Ord)]
pub struct SessionDateTime(pub DateTime<Utc>);

impl SessionDateTime {
    pub fn from_range(range: impl RangeBounds<DateTime<Utc>>) -> impl RangeBounds<SessionDateTime> {
        let start_bound = range.start_bound().map(|datetime| SessionDateTime(*datetime));
        let end_bound = range.end_bound().map(|datetime| SessionDateTime(*datetime));

        (start_bound, end_bound)
    }
}