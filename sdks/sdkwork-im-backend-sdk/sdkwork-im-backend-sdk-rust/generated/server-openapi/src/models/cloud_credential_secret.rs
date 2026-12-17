use serde::{Deserialize, Serialize};

use crate::models::{CloudCredential};

#[derive(Serialize, Deserialize, Debug, Clone, Default)]
pub struct CloudCredentialSecret {
    pub credential: CloudCredential,

    pub secret: String,
}
