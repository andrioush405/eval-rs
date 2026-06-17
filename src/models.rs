use async_graphql::{Enum, InputObject, SimpleObject};
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    A,
    B,
    Tie,
    BothWeak,
}

impl Verdict {
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::A => "a",
            Verdict::B => "b",
            Verdict::Tie => "tie",
            Verdict::BothWeak => "both_weak",
        }
    }

    pub fn parse(s: &str) -> Result<Self, AppError> {
        match s {
            "a" => Ok(Verdict::A),
            "b" => Ok(Verdict::B),
            "tie" => Ok(Verdict::Tie),
            "both_weak" => Ok(Verdict::BothWeak),
            other => Err(AppError::Validation(format!("unknown verdict: {other}"))),
        }
    }
}

#[derive(Debug, Clone, Serialize, SimpleObject)]
pub struct Rating {
    pub id: i64,
    pub verdict: Verdict,
    pub note: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, SimpleObject)]
pub struct Evaluation {
    pub id: i64,
    pub prompt: String,
    pub model_a: String,
    pub response_a: String,
    pub model_b: String,
    pub response_b: String,
    pub created_at: String,
    pub ratings: Vec<Rating>,
}

#[derive(Debug, Clone, Serialize, SimpleObject)]
pub struct VerdictCounts {
    pub a: i64,
    pub b: i64,
    pub tie: i64,
    pub both_weak: i64,
}

#[derive(Debug, Clone, Serialize, SimpleObject)]
pub struct Stats {
    pub total: i64,
    pub rated: i64,
    pub decided: i64,
    pub a_win_rate: Option<f64>,
    pub counts: VerdictCounts,
}

// Shared input for both REST (deserialize) and GraphQL (InputObject).
#[derive(Debug, Clone, serde::Deserialize, InputObject)]
pub struct NewEvaluation {
    pub prompt: String,
    pub model_a: String,
    pub response_a: String,
    pub model_b: String,
    pub response_b: String,
}

impl NewEvaluation {
    pub fn validate(&self) -> Result<(), AppError> {
        let blank = |s: &str| s.trim().is_empty();
        if blank(&self.prompt) {
            return Err(AppError::Validation("prompt is required".into()));
        }
        if blank(&self.model_a) || blank(&self.model_b) {
            return Err(AppError::Validation("both model names are required".into()));
        }
        if blank(&self.response_a) || blank(&self.response_b) {
            return Err(AppError::Validation("both responses are required".into()));
        }
        Ok(())
    }
}
