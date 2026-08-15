use crate::data::RunId;

#[derive(Clone, Debug)]
pub struct RunInfo {
    pub run_id: RunId,
    pub distance: Option<f64>,
}