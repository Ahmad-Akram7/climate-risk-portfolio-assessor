//! Hazard-specific observation interpretation. This crate does not infer damage.

use std::collections::HashSet;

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
pub enum AnnualBurnStatus { Burned, Unburned, Incomplete, Water }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnnualPixelSummary {
    pub year: u16,
    pub status: AnnualBurnStatus,
    pub valid_months: u8,
    pub burned_months: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AnnualBurnHistory {
    pub complete_years: u32,
    pub burned_years: u32,
    pub incomplete_years: u32,
    pub water_years: u32,
}

impl AnnualBurnHistory {
    pub fn from_summaries(summaries: &[AnnualPixelSummary]) -> Result<Self, Mcd64Error> {
        let mut years = HashSet::with_capacity(summaries.len());
        let mut result = Self::default();
        for summary in summaries {
            if !years.insert(summary.year) { return Err(Mcd64Error::DuplicateYear(summary.year)); }
            match summary.status {
                AnnualBurnStatus::Burned => { result.complete_years += 1; result.burned_years += 1; }
                AnnualBurnStatus::Unburned => result.complete_years += 1,
                AnnualBurnStatus::Incomplete => result.incomplete_years += 1,
                AnnualBurnStatus::Water => result.water_years += 1,
            }
        }
        Ok(result)
    }

    /// Historical mapped-burn frequency, not a forecast or calibrated future probability.
    pub fn observed_burned_year_fraction(self) -> Option<f64> {
        (self.complete_years > 0).then(|| f64::from(self.burned_years) / f64::from(self.complete_years))
    }
}

pub fn classify_mcd64a1_year(year: u16, observations: &[Mcd64MonthlyPixel]) -> Result<AnnualPixelSummary, Mcd64Error> {
    if !(2001..=2100).contains(&year) { return Err(Mcd64Error::InvalidYear(year)); }
    if observations.len() != 12 { return Err(Mcd64Error::ExpectedTwelveMonths(observations.len())); }

    let mut months = [None; 12];
    for observation in observations {
        if observation.year != year {
            return Err(Mcd64Error::YearMismatch { expected: year, actual: observation.year });
        }
        if !(1..=12).contains(&observation.month) { return Err(Mcd64Error::InvalidMonth(observation.month)); }
        let index = usize::from(observation.month - 1);
        if months[index].replace(*observation).is_some() { return Err(Mcd64Error::DuplicateMonth(observation.month)); }
        if !(-2..=366).contains(&observation.burn_date) { return Err(Mcd64Error::InvalidBurnDate(observation.burn_date)); }
    }

    let mut water_months = 0_u8;
    let mut valid_months = 0_u8;
    let mut burned_months = 0_u8;
    let mut incomplete = false;

    for (index, observation) in months.iter().enumerate() {
        let Some(observation) = observation else {
            return Err(Mcd64Error::ExpectedTwelveMonths(months.iter().flatten().count()));
        };
        let month = (index + 1) as u8;
        let land = observation.qa & 0b0000_0001 != 0;
        let valid = observation.qa & 0b0000_0010 != 0;
        let shortened = observation.qa & 0b0000_0100 != 0;
        let special_condition = (observation.qa >> 5) & 0b0000_0111;

        if !land {
            if observation.burn_date != -2 || valid {
                return Err(Mcd64Error::InconsistentLandWaterFlags { month });
            }
            water_months += 1;
            continue;
        }
        if observation.burn_date == -2 { return Err(Mcd64Error::InconsistentLandWaterFlags { month }); }

        if observation.burn_date > 0 {
            let (first, last) = month_day_range(year, month);
            if !(first..=last).contains(&observation.burn_date) {
                return Err(Mcd64Error::BurnDateOutsideMonth { month, day_of_year: observation.burn_date });
            }
            burned_months += 1;
        }

        let reliable_unburned = observation.burn_date == 0 && special_condition == 0;
        let reliable_burned = observation.burn_date > 0;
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

    Ok(AnnualPixelSummary { year, status, valid_months, burned_months })
}

fn month_day_range(year: u16, month: u8) -> (i16, i16) {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [31_i16, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let start = lengths[..usize::from(month - 1)].iter().sum::<i16>() + 1;
    (start, start + lengths[usize::from(month - 1)] - 1)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mcd64Error {
    InvalidYear(u16), ExpectedTwelveMonths(usize), YearMismatch { expected: u16, actual: u16 },
    InvalidMonth(u8), DuplicateMonth(u8), DuplicateYear(u16), InvalidBurnDate(i16),
    InconsistentLandWaterFlags { month: u8 }, BurnDateOutsideMonth { month: u8, day_of_year: i16 },
}
impl std::fmt::Display for Mcd64Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidYear(y) => write!(f, "unsupported MCD64A1 year: {y}"),
            Self::ExpectedTwelveMonths(n) => write!(f, "expected 12 unique monthly records, found {n}"),
            Self::YearMismatch { expected, actual } => write!(f, "expected year {expected}, found {actual}"),
            Self::InvalidMonth(m) => write!(f, "invalid calendar month: {m}"),
            Self::DuplicateMonth(m) => write!(f, "duplicate MCD64A1 month: {m}"),
            Self::DuplicateYear(y) => write!(f, "duplicate annual summary: {y}"),
            Self::InvalidBurnDate(d) => write!(f, "invalid MCD64A1 burn date value: {d}"),
            Self::InconsistentLandWaterFlags { month } => write!(f, "inconsistent land/water flags in month {month}"),
            Self::BurnDateOutsideMonth { month, day_of_year } => write!(f, "burn day {day_of_year} is outside month {month}"),
        }
    }
}
impl std::error::Error for Mcd64Error {}

#[cfg(test)]
mod tests {
    use super::*;

    fn year(year: u16) -> Vec<Mcd64MonthlyPixel> {
        (1..=12).map(|month| Mcd64MonthlyPixel { year, month, burn_date: 0, qa: 0b0000_0011 }).collect()
    }

    #[test]
    fn classifies_complete_unburned_and_burned_years() {
        let mut samples = year(2023);
        assert_eq!(classify_mcd64a1_year(2023, &samples).unwrap().status, AnnualBurnStatus::Unburned);
        samples[5].burn_date = 160;
        assert_eq!(classify_mcd64a1_year(2023, &samples).unwrap().status, AnnualBurnStatus::Burned);
    }

    #[test]
    fn rejects_incomplete_negative_evidence() {
        for qa in [0b0000_0001, 0b0000_0111, 0b0010_0011] {
            let mut samples = year(2024);
            samples[0].qa = qa;
            assert_eq!(classify_mcd64a1_year(2024, &samples).unwrap().status, AnnualBurnStatus::Incomplete);
        }
    }

    #[test]
    fn requires_twelve_months_and_unique_months() {
        let mut samples = year(2024);
        samples.pop();
        assert!(matches!(classify_mcd64a1_year(2024, &samples), Err(Mcd64Error::ExpectedTwelveMonths(_))));
        let mut samples = year(2024);
        samples[1].month = 1;
        assert_eq!(classify_mcd64a1_year(2024, &samples), Err(Mcd64Error::DuplicateMonth(1)));
    }

    #[test]
    fn validates_burn_day_against_month_and_leap_year() {
        let mut samples = year(2024);
        samples[1].burn_date = 61;
        assert!(matches!(classify_mcd64a1_year(2024, &samples), Err(Mcd64Error::BurnDateOutsideMonth { month: 2, .. })));
        samples[1].burn_date = 60;
        assert_eq!(classify_mcd64a1_year(2024, &samples).unwrap().status, AnnualBurnStatus::Burned);
    }

    #[test]
    fn excludes_water_and_incomplete_years_from_observed_fraction() {
        let burned = AnnualPixelSummary { year: 2020, status: AnnualBurnStatus::Burned, valid_months: 12, burned_months: 1 };
        let water = AnnualPixelSummary { year: 2021, status: AnnualBurnStatus::Water, valid_months: 0, burned_months: 0 };
        let incomplete = AnnualPixelSummary { year: 2022, status: AnnualBurnStatus::Incomplete, valid_months: 11, burned_months: 0 };
        let unburned = AnnualPixelSummary { year: 2023, status: AnnualBurnStatus::Unburned, valid_months: 12, burned_months: 0 };
        let history = AnnualBurnHistory::from_summaries(&[burned, water, incomplete, unburned]).unwrap();
        assert_eq!(history.complete_years, 2);
        assert_eq!(history.burned_years, 1);
        assert_eq!(history.incomplete_years, 1);
        assert_eq!(history.water_years, 1);
        assert_eq!(history.observed_burned_year_fraction(), Some(0.5));
    }

    #[test]
    fn rejects_inconsistent_water_and_land_flags() {
        let mut samples = year(2024);
        samples[0].burn_date = -2;
        assert!(matches!(classify_mcd64a1_year(2024, &samples), Err(Mcd64Error::InconsistentLandWaterFlags { month: 1 })));
        let mut water = year(2024);
        for sample in &mut water { sample.qa = 0; sample.burn_date = -2; }
        assert_eq!(classify_mcd64a1_year(2024, &water).unwrap().status, AnnualBurnStatus::Water);
    }
}
