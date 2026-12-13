//! Transparent risk calculations. No unobserved tail is silently extrapolated.

use std::fmt;

/// Annual exceedance probability in [0,1] and loss in one consistent currency unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExceedancePoint {
    pub probability: f64,
    pub loss: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExceedanceCurve {
    points: Vec<ExceedancePoint>,
}

impl ExceedanceCurve {
    pub fn new(points: Vec<ExceedancePoint>) -> Result<Self, RiskError> {
        if points.len() < 2 {
            return Err(RiskError::InsufficientPoints);
        }
        for (index, point) in points.iter().enumerate() {
            if !point.probability.is_finite()
                || !point.loss.is_finite()
                || !(0.0..=1.0).contains(&point.probability)
                || point.loss < 0.0
            {
                return Err(RiskError::InvalidPoint { index });
            }
            if index > 0 {
                let previous = points[index - 1];
                if point.probability <= previous.probability {
                    return Err(RiskError::ProbabilitiesNotStrictlyIncreasing { index });
                }
                if point.loss > previous.loss {
                    return Err(RiskError::LossMustNotIncreaseWithProbability { index });
                }
            }
        }
        if points[0].probability != 0.0 || points[points.len() - 1].probability != 1.0 {
            return Err(RiskError::CurveMustSpanZeroToOne);
        }
        Ok(Self { points })
    }
    pub fn points(&self) -> &[ExceedancePoint] {
        &self.points
    }

    /// Trapezoidal integral of the supplied piecewise-linear curve over p=0..1.
    /// The result has the same currency unit as loss; validity depends on the
    /// supplied curve, its endpoint assumptions and the documented tail method.
    pub fn expected_annual_loss(&self) -> f64 {
        self.points
            .windows(2)
            .map(|pair| {
                let width = pair[1].probability - pair[0].probability;
                width * (pair[0].loss + pair[1].loss) / 2.0
            })
            .sum()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RiskError {
    InsufficientPoints,
    InvalidPoint { index: usize },
    ProbabilitiesNotStrictlyIncreasing { index: usize },
    LossMustNotIncreaseWithProbability { index: usize },
    CurveMustSpanZeroToOne,
}
impl fmt::Display for RiskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InsufficientPoints => write!(f, "curve requires at least two points"),
            Self::InvalidPoint { index } => write!(f, "invalid curve point at index {index}"),
            Self::ProbabilitiesNotStrictlyIncreasing { index } => {
                write!(f, "probabilities must strictly increase at index {index}")
            }
            Self::LossMustNotIncreaseWithProbability { index } => write!(
                f,
                "loss must not increase with exceedance probability at index {index}"
            ),
            Self::CurveMustSpanZeroToOne => {
                write!(f, "curve must explicitly span probability 0 to 1")
            }
        }
    }
}
impl std::error::Error for RiskError {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integrates_linear_curve() {
        let c = ExceedanceCurve::new(vec![
            ExceedancePoint {
                probability: 0.0,
                loss: 100.0,
            },
            ExceedancePoint {
                probability: 1.0,
                loss: 0.0,
            },
        ])
        .unwrap();
        assert!((c.expected_annual_loss() - 50.0).abs() < 1e-12);
    }
    #[test]
    fn integrates_piecewise_curve() {
        let c = ExceedanceCurve::new(vec![
            ExceedancePoint {
                probability: 0.0,
                loss: 100.0,
            },
            ExceedancePoint {
                probability: 0.5,
                loss: 40.0,
            },
            ExceedancePoint {
                probability: 1.0,
                loss: 0.0,
            },
        ])
        .unwrap();
        assert!((c.expected_annual_loss() - 45.0).abs() < 1e-12);
    }
    #[test]
    fn refuses_implicit_tail_extrapolation() {
        let c = ExceedanceCurve::new(vec![
            ExceedancePoint {
                probability: 0.01,
                loss: 100.0,
            },
            ExceedancePoint {
                probability: 1.0,
                loss: 0.0,
            },
        ]);
        assert_eq!(c, Err(RiskError::CurveMustSpanZeroToOne));
    }
    #[test]
    fn rejects_non_monotone_curve() {
        let c = ExceedanceCurve::new(vec![
            ExceedancePoint {
                probability: 0.0,
                loss: 10.0,
            },
            ExceedancePoint {
                probability: 0.5,
                loss: 20.0,
            },
            ExceedancePoint {
                probability: 1.0,
                loss: 0.0,
            },
        ]);
        assert_eq!(
            c,
            Err(RiskError::LossMustNotIncreaseWithProbability { index: 1 })
        );
    }
}
