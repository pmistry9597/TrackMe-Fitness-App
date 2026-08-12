use crate::data::{Duration, ExerciseId, RunId, SessionId};

#[derive(Clone, Debug)]
pub struct SessionInfo {
    pub session_id: SessionId,
    // pub lift_info_ids: Vec<ExerciseId>, // All lifts part of this session in order
    pub session_type: SessionType,
    pub notes: String,
    
    pub duration: Duration,
}

#[derive(Clone, Debug)]
pub enum SessionType {
    Lift { lift_info_ids: Vec<ExerciseId>, },
    Run { run_id: Option<RunId>, }
}