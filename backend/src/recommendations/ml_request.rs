//! Bodies exchanged with `POST /recommendations` and `/recommendations/cart`.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::clients::{
    dtos::ClientProfile,
    models::{EducationLevel, IncomeBracket, Occupation, Sex},
};

/// Every field is optional for the ML service.
#[derive(Default, Serialize)]
pub struct MlRequest {
    pub client_id: Option<i64>,
    pub cart_product_ids: Vec<i64>,
    pub k: usize,
    #[serde(flatten)]
    pub profile: MlProfile,
}

/// Left empty unless the client consented to profiling.
#[derive(Default, Serialize)]
pub struct MlProfile {
    #[serde(skip_serializing_if = "Option::is_none")]
    sex: Option<Sex>,
    #[serde(skip_serializing_if = "Option::is_none")]
    age: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    occupation: Option<Occupation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    education: Option<EducationLevel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    income: Option<IncomeBracket>,
    #[serde(skip_serializing_if = "Option::is_none")]
    household_size: Option<i16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    governorate: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    interests: Option<Vec<i32>>,
}

impl MlProfile {
    /// Values are brought into the ranges accepted by the ML service.
    pub fn new(profile: ClientProfile, today: NaiveDate) -> Self {
        if !profile.consent_profiling {
            return Self::default();
        }
        Self {
            sex: profile.sex,
            age: profile
                .birth_date
                .and_then(|birth| today.years_since(birth))
                .filter(|age| (10..=110).contains(age)),
            occupation: profile.occupation,
            education: profile.education_level,
            income: profile.income_bracket,
            household_size: profile.household_size.map(|size| size.clamp(1, 15)),
            governorate: profile.governorate,
            interests: Some(profile.interests).filter(|ids| !ids.is_empty()),
        }
    }
}

#[derive(Deserialize)]
pub struct MlResponse {
    pub mode: String,
    pub items: Vec<MlItem>,
}

/// The other fields are read from the database, which is up to date.
#[derive(Deserialize)]
pub struct MlItem {
    pub product_id: i64,
    pub already_bought: bool,
    #[serde(default)]
    pub related_to_product_id: Option<i64>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn profile(consent_profiling: bool) -> ClientProfile {
        ClientProfile {
            birth_date: NaiveDate::from_ymd_opt(1998, 11, 28),
            sex: Some(Sex::F),
            governorate: Some("Gabès".into()),
            city: Some("Gabès".into()),
            occupation: Some(Occupation::SansEmploi),
            education_level: None,
            marital_status: None,
            household_size: Some(18),
            income_bracket: None,
            consent_profiling,
            interests: vec![],
        }
    }

    fn body(consent: bool) -> serde_json::Value {
        let today = NaiveDate::from_ymd_opt(2026, 11, 27).unwrap();
        serde_json::to_value(MlRequest {
            client_id: Some(45),
            cart_product_ids: vec![],
            k: 6,
            profile: MlProfile::new(profile(consent), today),
        })
        .unwrap()
    }

    #[test]
    fn sends_no_profile_without_consent() {
        assert_eq!(
            body(false),
            json!({"client_id": 45, "cart_product_ids": [], "k": 6})
        );
    }

    #[test]
    fn sends_the_consented_profile_in_the_ml_format() {
        assert_eq!(
            body(true),
            json!({
                "client_id": 45, "cart_product_ids": [], "k": 6, "sex": "F", "age": 27,
                "occupation": "sans_emploi", "household_size": 15, "governorate": "Gabès"
            })
        );
    }
}
