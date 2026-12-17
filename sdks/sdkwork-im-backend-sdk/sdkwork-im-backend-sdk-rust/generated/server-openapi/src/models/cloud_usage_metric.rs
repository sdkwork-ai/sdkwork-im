use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudUsageMetric {
    pub metric: String,

    pub quantity: String,
}
