use serde::{Deserialize, Serialize};

use crate::models::{CloudUsageMetric};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudUsageSummary {
    pub period: String,

    pub metrics: Vec<CloudUsageMetric>,
}
