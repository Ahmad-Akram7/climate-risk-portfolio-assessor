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

/// Empirical annual probability of at least one event, derived from complete years.
///
/// Input years must be independently classified as event/no-event after event
/// deduplication and declustering. The 95% interval is a Wilson score interval
/// for a Bernoulli annual-occurrence process; it is not a climate-trend model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AnnualOccurrenceEstimate {
    observed_years: u32,
    event_years: u32,
    probability: f64,
    lower_95: f64,
    upper_95: f64,
}

impl AnnualOccurrenceEstimate {
    /// Completeness may be true only after catalogue coverage, event definition,
    /// duplicate handling and valid observation years have been checked.
    pub fn from_complete_year_counts(
        observed_years: u32,
        event_years: u32,
        completeness_assessed: bool,
    ) -> Result<Self, RiskError> {
        if !completeness_assessed {
            return Err(RiskError::CatalogueCompletenessNotAssessed);
        }
        if observed_years == 0 || event_years > observed_years {
            return Err(RiskError::InvalidAnnualObservationCounts);
        }

        let n = f64::from(observed_years);
        let p = f64::from(event_years) / n;
        let z = 1.959_963_984_540_054_f64;
        let z2 = z * z;
        let denominator = 1.0 + z2 / n;
        let center = (p + z2 / (2.0 * n)) / denominator;
        let half_width = z * (p * (1.0 - p) / n + z2 / (4.0 * n * n)).sqrt() / denominator;

        Ok(Self {
            observed_years,
            event_years,
            probability: p,
            lower_95: (center - half_width).max(0.0),
            upper_95: (center + half_width).min(1.0),
        })
    }

    pub fn observed_years(self) -> u32 {
        self.observed_years
    }

    pub fn event_years(self) -> u32 {
        self.event_years
    }

    pub fn annual_probability(self) -> f64 {
        self.probability
    }

    pub fn annual_probability_interval_95(self) -> (f64, f64) {
        (self.lower_95, self.upper_95)
    }

    /// Stationary independent-year extrapolation: P(at least one event in H years).
    pub fn probability_within_years(self, horizon_years: f64) -> Result<f64, RiskError> {
        if !horizon_years.is_finite() || horizon_years < 0.0 {
            return Err(RiskError::InvalidTimeHorizon);
        }
        Ok(1.0 - (1.0 - self.probability).powf(horizon_years))
    }

    /// Transform the annual Wilson interval to a multi-year occurrence interval.
    pub fn probability_interval_within_years(
        self,
        horizon_years: f64,
    ) -> Result<(f64, f64), RiskError> {
        if !horizon_years.is_finite() || horizon_years < 0.0 {
            return Err(RiskError::InvalidTimeHorizon);
        }
        let lower = 1.0 - (1.0 - self.lower_95).powf(horizon_years);
        let upper = 1.0 - (1.0 - self.upper_95).powf(horizon_years);
        Ok((lower, upper))
    }

    /// Empirical reciprocal annual probability; None when no event was observed.
    pub fn empirical_return_period_years(self) -> Option<f64> {
        (self.probability > 0.0).then(|| 1.0 / self.probability)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RiskError {
    InsufficientPoints,
    InvalidPoint { index: usize },
    ProbabilitiesNotStrictlyIncreasing { index: usize },
    LossMustNotIncreaseWithProbability { index: usize },
    CurveMustSpanZeroToOne,
    CatalogueCompletenessNotAssessed,
    InvalidAnnualObservationCounts,
    InvalidTimeHorizon,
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
            Self::CatalogueCompletenessNotAssessed => {
                write!(
                    f,
                    "event catalogue completeness must be assessed before estimating probability"
                )
            }
            Self::InvalidAnnualObservationCounts => {
                write!(
                    f,
                    "observed years must be positive and event years cannot exceed observed years"
                )
            }
            Self::InvalidTimeHorizon => {
                write!(f, "time horizon must be finite and non-negative")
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

#[cfg(test)]
mod annual_occurrence_tests {
    use super::*;

    #[test]
    fn estimates_empirical_annual_probability_from_complete_years() {
        let estimate = AnnualOccurrenceEstimate::from_complete_year_counts(100, 10, true).unwrap();
        assert!((estimate.annual_probability() - 0.1).abs() < 1e-12);
        let (lower, upper) = estimate.annual_probability_interval_95();
        assert!(lower < 0.1 && upper > 0.1);
        assert!((estimate.empirical_return_period_years().unwrap() - 10.0).abs() < 1e-12);
    }

    #[test]
    fn derives_multi_year_probability_from_stationary_annual_probability() {
        let estimate =
            AnnualOccurrenceEstimate::from_complete_year_counts(100, 10, true).unwrap();
        let probability = estimate.probability_within_years(10.0).unwrap();
        assert!((probability - (1.0 - 0.9_f64.powi(10))).abs() < 1e-12);
        let (lower, upper) = estimate.probability_interval_within_years(10.0).unwrap();
        assert!(lower < probability && upper > probability);
    }

    #[test]
    fn zero_observed_event_years_has_nonzero_upper_uncertainty() {
        let estimate = AnnualOccurrenceEstimate::from_complete_year_counts(30, 0, true).unwrap();
        let (lower, upper) = estimate.annual_probability_interval_95();
        assert_eq!(lower, 0.0);
        assert!(upper > 0.0);
        assert_eq!(estimate.empirical_return_period_years(), None);
    }

    #[test]
    fn refuses_unassessed_or_invalid_catalogue_counts() {
        assert_eq!(
            AnnualOccurrenceEstimate::from_complete_year_counts(30, 2, false),
            Err(RiskError::CatalogueCompletenessNotAssessed)
        );
        assert_eq!(
            AnnualOccurrenceEstimate::from_complete_year_counts(10, 11, true),
            Err(RiskError::InvalidAnnualObservationCounts)
        );
        assert_eq!(
            AnnualOccurrenceEstimate::from_complete_year_counts(0, 0, true),
            Err(RiskError::InvalidAnnualObservationCounts)
        );
    }
}
