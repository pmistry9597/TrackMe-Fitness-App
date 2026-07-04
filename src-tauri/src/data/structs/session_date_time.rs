use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(PartialEq, Eq, Hash, Clone, Copy, Serialize, Deserialize, Debug, PartialOrd, Ord)]
pub struct SessionDateTime(pub DateTime<Utc>);