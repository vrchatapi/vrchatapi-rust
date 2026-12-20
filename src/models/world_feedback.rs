use crate::models;
use serde::{Deserialize, Serialize};

#[serde_with::serde_as]
#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldFeedback {
    #[serde(rename = "reportCount")]
    pub report_count: i32,
    #[serde(rename = "reportReasons")]
    pub report_reasons: Vec<serde_json::Value>,
    #[serde(rename = "reportScore")]
    pub report_score: f64,
}

impl WorldFeedback {
    pub fn new(
        report_count: i32,
        report_reasons: Vec<serde_json::Value>,
        report_score: f64,
    ) -> WorldFeedback {
        WorldFeedback {
            report_count,
            report_reasons,
            report_score,
        }
    }
}
