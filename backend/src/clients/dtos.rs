//! Request and response body of the client profile routes.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use super::models::{EducationLevel, IncomeBracket, MaritalStatus, Occupation, Sex};

/// Optional information given by a client after registration.
#[derive(Serialize, Deserialize, FromRow)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
pub struct ClientProfile {
    /// `YYYY-MM-DD`, not in the future.
    pub birth_date: Option<NaiveDate>,
    pub sex: Option<Sex>,
    /// Governorate name, for example `Tunis` or `Gabès`.
    pub governorate: Option<String>,
    pub city: Option<String>,
    pub occupation: Option<Occupation>,
    pub education_level: Option<EducationLevel>,
    pub marital_status: Option<MaritalStatus>,
    /// Between 1 and 20.
    pub household_size: Option<i16>,
    pub income_bracket: Option<IncomeBracket>,
    /// The profile may be used for suggestions only if this is `true`.
    #[serde(default)]
    pub consent_profiling: bool,
    /// Ids of the product categories the client is interested in.
    #[serde(default)]
    pub interests: Vec<i32>,
}
