//! Values allowed by the `CHECK` constraints of the `clients` table.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[sqlx(type_name = "text")]
pub enum Sex {
    F,
    M,
}

#[derive(Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum Occupation {
    Etudiant,
    Employe,
    Fonctionnaire,
    Independant,
    Ouvrier,
    SansEmploi,
    Retraite,
    Autre,
}

#[derive(Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum EducationLevel {
    Primaire,
    Secondaire,
    Baccalaureat,
    Licence,
    Master,
    Doctorat,
}

#[derive(Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum MaritalStatus {
    Celibataire,
    Marie,
    Divorce,
    Veuf,
}

#[derive(Clone, Copy, Serialize, Deserialize, sqlx::Type)]
#[cfg_attr(feature = "openapi", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum IncomeBracket {
    Faible,
    Moyen,
    Eleve,
}
