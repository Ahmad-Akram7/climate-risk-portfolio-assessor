//! Hazard-specific observation interpretation. This crate does not infer damage.

use std::collections::HashSet;

/// One pixel's monthly MCD64A1 Collection 6.1 BurnDate and QA values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mcd64MonthlyPixel {
    pub year: u16,
    pub month: u8,
    /// Ordinal day of year; 0 unburned, -1 unmapped, -2 water, 1..=366 burned.
    pub burn_date: i16,
    /// MCD64A1 QA bit field.
    pub qa: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnnualBurnStatus {
    Burned,
    Unburned,
    Incomplete,
    Water,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnualPixelSummary {
    pub year: u16,
    pub status: AnnualBurnStatus,
    /// Months with valid data and a full mapping period.
    pub valid_months: u8,
    /// Months with a positive BurnDate and the valid-data bit set.
    /// This may be nonzero for an incomplete year; incomplete years are excluded
    /// from the annual fraction.
    pub burned_months: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnnualBurnHistory {
    complete_years: u32,
    burned_years: u32,
    incomplete_years: u32,
    water_years: u32,
}

impl AnnualBurnHistory {
    pub fn complete_years(self) -> u32 {
        self.complete_years
    }

    pub fn burned_years(self) -> u32 {
        self.burned_years
    }

    pub fn incomplete_years(self) -> u32 {
        self.incomplete_years
    }

    pub fn water_years(self) -> u32 {
        self.water_years
    }

    pub fn from_summaries(summaries: &[AnnualPixelSummary]) -> Result<Self, Mcd64Error> {
        let mut years = HashSet::with_capacity(summaries.len());
        let mut result = Self::default();
        for summary in summaries {
            if summary.year == 0 {
                return Err(Mcd64Error::InvalidYear(0));
            }
            if !years.insert(summary.year) {
                return Err(Mcd64Error::DuplicateYear(summary.year));
            }
            validate_summary(summary)?;
            match summary.status {
                AnnualBurnStatus::Burned => {
                    result.complete_years += 1;
                    result.burned_years += 1;
                }
                AnnualBurnStatus::Unburned => result.complete_years += 1,
                AnnualBurnStatus::Incomplete => result.incomplete_years += 1,
                AnnualBurnStatus::Water => result.water_years += 1,
            }
        }
        Ok(result)
    }

    /// Historical mapped-burn frequency, not a forecast or calibrated future probability.
    pub fn observed_burned_year_fraction(self) -> Option<f64> {
        (self.complete_years > 0)
            .then(|| f64::from(self.burned_years) / f64::from(self.complete_years))
    }
}

fn validate_summary(summary: &AnnualPixelSummary) -> Result<(), Mcd64Error> {
    if summary.valid_months > 12 || summary.burned_months > 12 {
        return Err(Mcd64Error::InvalidAnnualSummary(summary.year));
    }
    let valid = summary.valid_months;
    let burned = summary.burned_months;
    let consistent = match summary.status {
        AnnualBurnStatus::Burned => valid == 12 && burned > 0,
        AnnualBurnStatus::Unburned => valid == 12 && burned == 0,
        AnnualBurnStatus::Incomplete => valid < 12,
        AnnualBurnStatus::Water => valid == 0 && burned == 0,
    };
    if consistent {
        Ok(())
    } else {
        Err(Mcd64Error::InvalidAnnualSummary(summary.year))
    }
}

/// Classify the available monthly observations for one pixel-year.
///
/// Missing months are represented as Incomplete rather than as errors or
/// unburned observations. Years outside the actual collection availability
/// must be excluded by the product/granule discovery layer, not by a guessed
/// hard-coded future year limit here.
pub fn classify_mcd64a1_year(
    year: u16,
    observations: &[Mcd64MonthlyPixel],
) -> Result<AnnualPixelSummary, Mcd64Error> {
    if year == 0 {
        return Err(Mcd64Error::InvalidYear(year));
    }
    if observations.len() > 12 {
        return Err(Mcd64Error::TooManyMonthlyRecords(observations.len()));
    }

    let mut months = [None; 12];
    for observation in observations {
        if observation.year != year {
            return Err(Mcd64Error::YearMismatch {
                expected: year,
                actual: observation.year,
            });
        }
        if !(1..=12).contains(&observation.month) {
            return Err(Mcd64Error::InvalidMonth(observation.month));
        }
        let index = usize::from(observation.month - 1);
        if months[index].replace(*observation).is_some() {
            return Err(Mcd64Error::DuplicateMonth(observation.month));
        }
        if !(-2..=366).contains(&observation.burn_date) {
            return Err(Mcd64Error::InvalidBurnDate(observation.burn_date));
        }
        // QA bit 4 is reserved and specified as zero by the product guide.
        if observation.qa & 0b0001_0000 != 0 {
            return Err(Mcd64Error::ReservedQaBitSet {
                month: observation.month,
            });
        }
    }

    let mut water_months = 0_u8;
    let mut valid_months = 0_u8;
    let mut burned_months = 0_u8;
    let mut incomplete = false;

    for (index, observation) in months.iter().enumerate() {
        let Some(observation) = observation else {
            incomplete = true;
            continue;
        };
        let month = (index + 1) as u8;
        let land = observation.qa & 0b0000_0001 != 0;
        let valid = observation.qa & 0b0000_0010 != 0;
        let shortened = observation.qa & 0b0000_0100 != 0;
        let special_condition = (observation.qa >> 5) & 0b0000_0111;

        if special_condition > 5 {
            return Err(Mcd64Error::ReservedSpecialCondition {
                month,
                code: special_condition,
            });
        }

        if !land {
            if observation.burn_date != -2 || valid || special_condition != 0 {
                return Err(Mcd64Error::InconsistentLandWaterFlags { month });
            }
            water_months += 1;
            incomplete = true;
            continue;
        }
        if observation.burn_date == -2 {
            return Err(Mcd64Error::InconsistentLandWaterFlags { month });
        }

        if observation.burn_date == -1 {
            if valid || special_condition != 0 {
                return Err(Mcd64Error::InconsistentUnmappedFlags { month });
            }
            incomplete = true;
            continue;
        }

        if observation.burn_date > 0 {
            let (first, last) = month_day_range(year, month);
            if !(first..=last).contains(&observation.burn_date) {
                return Err(Mcd64Error::BurnDateOutsideMonth {
                    month,
                    day_of_year: observation.burn_date,
                });
            }
            if special_condition != 0 {
                return Err(Mcd64Error::SpecialConditionOnNonUnburned { month });
            }
            if valid {
                burned_months += 1;
            }
        }

        let reliable_unburned = observation.burn_date == 0 && special_condition == 0;
        let reliable_burned = observation.burn_date > 0 && valid;
        if !valid || shortened || (!reliable_burned && !reliable_unburned) {
            incomplete = true;
        } else {
            valid_months += 1;
        }
    }

    let status = if water_months == 12 {
        AnnualBurnStatus::Water
    } else if water_months > 0 || incomplete || valid_months != 12 {
        AnnualBurnStatus::Incomplete
    } else if burned_months > 0 {
        AnnualBurnStatus::Burned
    } else {
        AnnualBurnStatus::Unburned
    };

    Ok(AnnualPixelSummary {
        year,
        status,
        valid_months,
        burned_months,
    })
}

fn month_day_range(year: u16, month: u8) -> (i16, i16) {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31_i16,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let start = lengths[..usize::from(month - 1)].iter().sum::<i16>() + 1;
    (start, start + lengths[usize::from(month - 1)] - 1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mcd64Error {
    InvalidYear(u16),
    TooManyMonthlyRecords(usize),
    YearMismatch { expected: u16, actual: u16 },
    InvalidMonth(u8),
    DuplicateMonth(u8),
    DuplicateYear(u16),
    InvalidBurnDate(i16),
    ReservedQaBitSet { month: u8 },
    ReservedSpecialCondition { month: u8, code: u8 },
    InconsistentLandWaterFlags { month: u8 },
    InconsistentUnmappedFlags { month: u8 },
    SpecialConditionOnNonUnburned { month: u8 },
    BurnDateOutsideMonth { month: u8, day_of_year: i16 },
    InvalidAnnualSummary(u16),
}

impl std::fmt::Display for Mcd64Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidYear(y) => write!(f, "invalid MCD64A1 year: {y}"),
            Self::TooManyMonthlyRecords(n) => {
                write!(f, "expected at most 12 monthly records, found {n}")
            }
            Self::YearMismatch { expected, actual } => {
                write!(f, "expected year {expected}, found {actual}")
            }
            Self::InvalidMonth(m) => write!(f, "invalid calendar month: {m}"),
            Self::DuplicateMonth(m) => write!(f, "duplicate MCD64A1 month: {m}"),
            Self::DuplicateYear(y) => write!(f, "duplicate annual summary: {y}"),
            Self::InvalidBurnDate(d) => write!(f, "invalid MCD64A1 burn date value: {d}"),
            Self::ReservedQaBitSet { month } => {
                write!(f, "reserved QA bit 4 is set in month {month}")
            }
            Self::ReservedSpecialCondition { month, code } => {
                write!(f, "reserved special-condition code {code} in month {month}")
            }
            Self::InconsistentLandWaterFlags { month } => {
                write!(f, "inconsistent land/water flags in month {month}")
            }
            Self::InconsistentUnmappedFlags { month } => {
                write!(f, "inconsistent unmapped-pixel flags in month {month}")
            }
            Self::SpecialConditionOnNonUnburned { month } => {
                write!(
                    f,
                    "special-condition code on non-unburned pixel in month {month}"
                )
            }
            Self::BurnDateOutsideMonth { month, day_of_year } => {
                write!(f, "burn day {day_of_year} is outside month {month}")
            }
            Self::InvalidAnnualSummary(y) => {
                write!(f, "inconsistent annual burn summary for year {y}")
            }
        }
    }
}
impl std::error::Error for Mcd64Error {}

#[cfg(test)]
mod tests {
    use super::*;

    fn year(year: u16) -> Vec<Mcd64MonthlyPixel> {
        (1..=12)
            .map(|month| Mcd64MonthlyPixel {
                year,
                month,
                burn_date: 0,
                qa: 0b0000_0011,
            })
            .collect()
    }

    #[test]
    fn classifies_complete_unburned_and_burned_years() {
        let mut samples = year(2023);
        assert_eq!(
            classify_mcd64a1_year(2023, &samples).unwrap().status,
            AnnualBurnStatus::Unburned
        );
        samples[5].burn_date = 160;
        assert_eq!(
            classify_mcd64a1_year(2023, &samples).unwrap().status,
            AnnualBurnStatus::Burned
        );
    }

    #[test]
    fn classifier_rejects_year_zero() {
        assert_eq!(
            classify_mcd64a1_year(0, &[]),
            Err(Mcd64Error::InvalidYear(0))
        );
    }

    #[test]
    fn missing_months_and_partial_collection_years_are_incomplete() {
        let mut samples = year(2024);
        samples.remove(4);
        assert_eq!(
            classify_mcd64a1_year(2024, &samples).unwrap().status,
            AnnualBurnStatus::Incomplete
        );

        let endpoint_2000 = vec![
            Mcd64MonthlyPixel {
                year: 2000,
                month: 11,
                burn_date: 0,
                qa: 0b0000_0011,
            },
            Mcd64MonthlyPixel {
                year: 2000,
                month: 12,
                burn_date: 0,
                qa: 0b0000_0011,
            },
        ];
        assert_eq!(
            classify_mcd64a1_year(2000, &endpoint_2000).unwrap().status,
            AnnualBurnStatus::Incomplete
        );
        assert_eq!(
            classify_mcd64a1_year(2026, &year(2026)[..10])
                .unwrap()
                .status,
            AnnualBurnStatus::Incomplete
        );
        assert_eq!(
            classify_mcd64a1_year(2027, &[]).unwrap().status,
            AnnualBurnStatus::Incomplete
        );
    }

    #[test]
    fn rejects_incomplete_negative_evidence() {
        for qa in [0b0000_0001, 0b0000_0111, 0b0010_0011] {
            let mut samples = year(2024);
            samples[0].qa = qa;
            assert_eq!(
                classify_mcd64a1_year(2024, &samples).unwrap().status,
                AnnualBurnStatus::Incomplete
            );
        }
    }

    #[test]
    fn validates_burn_day_against_month_and_leap_year() {
        let mut samples = year(2024);
        samples[1].burn_date = 61;
        assert!(matches!(
            classify_mcd64a1_year(2024, &samples),
            Err(Mcd64Error::BurnDateOutsideMonth { month: 2, .. })
        ));
        samples[1].burn_date = 60;
        assert_eq!(
            classify_mcd64a1_year(2024, &samples).unwrap().status,
            AnnualBurnStatus::Burned
        );
    }

    #[test]
    fn excludes_water_and_incomplete_years_from_observed_fraction() {
        let burned = AnnualPixelSummary {
            year: 2020,
            status: AnnualBurnStatus::Burned,
            valid_months: 12,
            burned_months: 1,
        };
        let water = AnnualPixelSummary {
            year: 2021,
            status: AnnualBurnStatus::Water,
            valid_months: 0,
            burned_months: 0,
        };
        let incomplete = AnnualPixelSummary {
            year: 2022,
            status: AnnualBurnStatus::Incomplete,
            valid_months: 11,
            burned_months: 0,
        };
        let unburned = AnnualPixelSummary {
            year: 2023,
            status: AnnualBurnStatus::Unburned,
            valid_months: 12,
            burned_months: 0,
        };
        let history =
            AnnualBurnHistory::from_summaries(&[burned, water, incomplete, unburned]).unwrap();
        assert_eq!(history.complete_years(), 2);
        assert_eq!(history.burned_years(), 1);
        assert_eq!(history.incomplete_years(), 1);
        assert_eq!(history.water_years(), 1);
        assert_eq!(history.observed_burned_year_fraction(), Some(0.5));
    }

    #[test]
    fn validates_reserved_and_special_condition_qa_bits() {
        let mut samples = year(2024);
        samples[0].qa |= 0b0001_0000;
        assert!(matches!(
            classify_mcd64a1_year(2024, &samples),
            Err(Mcd64Error::ReservedQaBitSet { month: 1 })
        ));

        let mut samples = year(2024);
        samples[0].qa |= 0b1100_0000;
        assert!(matches!(
            classify_mcd64a1_year(2024, &samples),
            Err(Mcd64Error::ReservedSpecialCondition { month: 1, .. })
        ));

        let mut samples = year(2024);
        samples[0].qa |= 0b0010_0000;
        assert_eq!(
            classify_mcd64a1_year(2024, &samples).unwrap().status,
            AnnualBurnStatus::Incomplete
        );
    }

    #[test]
    fn bit_three_relabel_flag_does_not_invalidate_observations() {
        let mut samples = year(2024);
        samples[0].qa |= 0b0000_1000;
        assert_eq!(
            classify_mcd64a1_year(2024, &samples).unwrap().status,
            AnnualBurnStatus::Unburned
        );
    }

    #[test]
    fn shortened_positive_month_is_recorded_but_year_remains_incomplete() {
        let mut samples = year(2024);
        samples[5].burn_date = 160;
        samples[5].qa |= 0b0000_0100;
        let summary = classify_mcd64a1_year(2024, &samples).unwrap();
        assert_eq!(summary.status, AnnualBurnStatus::Incomplete);
        assert_eq!(summary.burned_months, 1);
    }

    #[test]
    fn unmapped_and_invalid_positive_burns_never_become_valid_burns() {
        let mut samples = year(2024);
        samples[0].burn_date = -1;
        samples[0].qa = 0b0000_0001;
        assert_eq!(
            classify_mcd64a1_year(2024, &samples).unwrap().status,
            AnnualBurnStatus::Incomplete
        );

        let mut samples = year(2024);
        samples[0].burn_date = 5;
        samples[0].qa = 0b0000_0001;
        let summary = classify_mcd64a1_year(2024, &samples).unwrap();
        assert_eq!(summary.status, AnnualBurnStatus::Incomplete);
        assert_eq!(summary.burned_months, 0);
    }

    #[test]
    fn rejects_contradictory_water_and_special_condition_flags() {
        let mut samples = year(2024);
        samples[0].burn_date = -2;
        assert!(matches!(
            classify_mcd64a1_year(2024, &samples),
            Err(Mcd64Error::InconsistentLandWaterFlags { month: 1 })
        ));

        let mut samples = year(2024);
        samples[0].qa = 0;
        samples[0].burn_date = -2;
        samples[0].qa |= 0b0010_0000;
        assert!(matches!(
            classify_mcd64a1_year(2024, &samples),
            Err(Mcd64Error::InconsistentLandWaterFlags { month: 1 })
        ));

        let mut water = year(2024);
        for sample in &mut water {
            sample.qa = 0;
            sample.burn_date = -2;
        }
        assert_eq!(
            classify_mcd64a1_year(2024, &water).unwrap().status,
            AnnualBurnStatus::Water
        );
    }

    #[test]
    fn empty_history_has_no_frequency() {
        let history = AnnualBurnHistory::default();
        assert_eq!(history.complete_years(), 0);
        assert_eq!(history.observed_burned_year_fraction(), None);
    }

    #[test]
    fn validates_all_calendar_month_boundaries() {
        for year_value in [2023, 2024] {
            for month in 1..=12 {
                let (first, last) = month_day_range(year_value, month);
                let mut first_day = year(year_value);
                first_day[usize::from(month - 1)].burn_date = first;
                assert_eq!(
                    classify_mcd64a1_year(year_value, &first_day)
                        .unwrap()
                        .status,
                    AnnualBurnStatus::Burned
                );

                let mut last_day = year(year_value);
                last_day[usize::from(month - 1)].burn_date = last;
                assert_eq!(
                    classify_mcd64a1_year(year_value, &last_day).unwrap().status,
                    AnnualBurnStatus::Burned
                );
            }
        }
        assert_eq!(month_day_range(2023, 12).1, 365);
        assert_eq!(month_day_range(2024, 12).1, 366);
    }

    #[test]
    fn validates_special_condition_codes_for_each_pixel_state() {
        for code in 1..=5 {
            let mut burned = year(2024);
            burned[0].burn_date = 5;
            burned[0].qa |= code << 5;
            assert!(matches!(
                classify_mcd64a1_year(2024, &burned),
                Err(Mcd64Error::SpecialConditionOnNonUnburned { month: 1 })
            ));

            let mut unmapped = year(2024);
            unmapped[0].burn_date = -1;
            unmapped[0].qa = 0b0000_0001 | (code << 5);
            assert!(matches!(
                classify_mcd64a1_year(2024, &unmapped),
                Err(Mcd64Error::InconsistentUnmappedFlags { month: 1 })
            ));

            let mut water = year(2024);
            water[0].burn_date = -2;
            water[0].qa = code << 5;
            assert!(matches!(
                classify_mcd64a1_year(2024, &water),
                Err(Mcd64Error::InconsistentLandWaterFlags { month: 1 })
            ));
        }

        for code in 6..=7 {
            let mut burned = year(2024);
            burned[0].burn_date = 5;
            burned[0].qa |= code << 5;
            assert!(matches!(
                classify_mcd64a1_year(2024, &burned),
                Err(Mcd64Error::ReservedSpecialCondition { month: 1, code: found }) if found == code
            ));

            let mut unmapped = year(2024);
            unmapped[0].burn_date = -1;
            unmapped[0].qa = 0b0000_0001 | (code << 5);
            assert!(matches!(
                classify_mcd64a1_year(2024, &unmapped),
                Err(Mcd64Error::ReservedSpecialCondition { month: 1, code: found }) if found == code
            ));

            let mut water = year(2024);
            water[0].burn_date = -2;
            water[0].qa = code << 5;
            assert!(matches!(
                classify_mcd64a1_year(2024, &water),
                Err(Mcd64Error::ReservedSpecialCondition { month: 1, code: found }) if found == code
            ));
        }
    }

    #[test]
    fn rejects_year_zero_in_annual_history() {
        let invalid = AnnualPixelSummary {
            year: 0,
            status: AnnualBurnStatus::Unburned,
            valid_months: 12,
            burned_months: 0,
        };
        assert_eq!(
            AnnualBurnHistory::from_summaries(&[invalid]),
            Err(Mcd64Error::InvalidYear(0))
        );
    }

    #[test]
    fn rejects_inconsistent_public_annual_summaries() {
        let invalid_cases = [
            AnnualPixelSummary {
                year: 2024,
                status: AnnualBurnStatus::Burned,
                valid_months: 12,
                burned_months: 0,
            },
            AnnualPixelSummary {
                year: 2025,
                status: AnnualBurnStatus::Unburned,
                valid_months: 11,
                burned_months: 0,
            },
            AnnualPixelSummary {
                year: 2026,
                status: AnnualBurnStatus::Incomplete,
                valid_months: 12,
                burned_months: 0,
            },
            AnnualPixelSummary {
                year: 2027,
                status: AnnualBurnStatus::Water,
                valid_months: 0,
                burned_months: 1,
            },
        ];
        for invalid in invalid_cases {
            assert_eq!(
                AnnualBurnHistory::from_summaries(&[invalid]),
                Err(Mcd64Error::InvalidAnnualSummary(invalid.year))
            );
        }

        let valid = AnnualPixelSummary {
            year: 2024,
            status: AnnualBurnStatus::Unburned,
            valid_months: 12,
            burned_months: 0,
        };
        assert_eq!(
            AnnualBurnHistory::from_summaries(&[valid, valid]),
            Err(Mcd64Error::DuplicateYear(2024))
        );

        let invalid = AnnualPixelSummary {
            year: 2024,
            status: AnnualBurnStatus::Burned,
            valid_months: 0,
            burned_months: 0,
        };
        assert_eq!(
            AnnualBurnHistory::from_summaries(&[invalid]),
            Err(Mcd64Error::InvalidAnnualSummary(2024))
        );
    }
}
