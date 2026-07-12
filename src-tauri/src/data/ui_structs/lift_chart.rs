use serde::Serialize;

#[derive(Debug, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LiftChartInfo {
    pub x_data: Vec<String>, // String of rfc 3339 dates, len same as below datas two as they should align
    pub reps_data: Vec<f64>,
    pub weight_data: Option<Vec<f64>>, // Option as not all lifts are weighted
    
    pub min_rfc3339: String,
    pub max_rfc3339: String,
}