use chrono::Datelike;

/// Lowest Advent of Code day (December 1st).
pub const MIN_DAY: u8 = 1;
/// Highest Advent of Code day (December 25th).
pub const MAX_DAY: u8 = 25;
/// First year Advent of Code ran.
pub const MIN_YEAR: u16 = 2015;

/// Offset from UTC used by Advent of Code for puzzle releases (EST, -05:00).
const EST_OFFSET_SECS: i32 = -5 * 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(u8);

impl Day {
    pub const fn new(day: u8) -> Option<Self> {
        if day >= MIN_DAY && day <= MAX_DAY {
            Some(Self(day))
        } else {
            None
        }
        
    }

    // Not part of the public API
    #[doc(hidden)]
    pub const fn __new_unchecked(day: u8) -> Self {
        Self(day)
    }

    pub fn into_inner(self) -> u8 {
        self.0
    }
}

impl std::str::FromStr for Day {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let day = s.parse::<u8>().map_err(|_| "Failed to parse day")?;
        Day::new(day).ok_or("Day must be between 1 and 25")
    }
}

impl std::fmt::Display for Day {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}", self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AocDate {
    pub year: u16,
    pub day: Day,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AocDateError {
    CannotInferDay { date: chrono::NaiveDate },
    CannotInferYear { date: chrono::NaiveDate },
}

impl std::fmt::Display for AocDateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AocDateError::CannotInferDay { date } => write!(
                f,
                "cannot infer Advent day from current date {date} (outside Dec {MIN_DAY}-{MAX_DAY}); pass a day explicitly"
            ),
            AocDateError::CannotInferYear { date } => write!(
                f,
                "cannot infer Advent year from current date {date}; pass a year or set AOC_YEAR"
            ),
        }
    }
}

impl std::error::Error for AocDateError {}

impl AocDate {
    pub const fn from_day_year(day: Day, year: u16) -> Self {
        Self { year, day }
    }

    /// Infers missing fields from `AOC_YEAR` and the current EST date.
    ///
    /// explicit `day` wins
    ///
    /// # Errors
    /// Returns [`AocDateError::CannotInferDay`] / [`AocDateError::CannotInferYear`]
    /// when no source provides the field.
    pub fn new(day: Option<Day>, year: Option<u16>) -> Result<Self, AocDateError> {
        let date = get_advent_of_code_date();

        let year = year
            .or_else(aoc_year_from_env)
            .or_else(|| get_current_year(&date))
            .ok_or(AocDateError::CannotInferYear { date })?;

        let day = match day {
            Some(day) => day,
            None => get_current_day(&date).ok_or(AocDateError::CannotInferDay { date })?,
        };

        Ok(Self { year, day })
    }
}

// Get the current date in the EST timezone, which is used by advent of code (-05:00).
fn get_advent_of_code_date() -> chrono::NaiveDate {
    const EST_OFFSET: chrono::FixedOffset = chrono::FixedOffset::east_opt(EST_OFFSET_SECS).unwrap();
    let utc_now = chrono::Utc::now();
    let est_now = utc_now.with_timezone(&EST_OFFSET);
    est_now.date_naive()
}

fn aoc_year_from_env() -> Option<u16> {
    std::env::var("AOC_YEAR").ok().and_then(|x| x.parse().ok())
}

fn get_current_year(date: &chrono::NaiveDate) -> Option<u16> {
    let year_as_u16 = date.year() as u16;
    if year_as_u16 >= MIN_YEAR { Some(year_as_u16) } else { None }
}

fn get_current_day(date: &chrono::NaiveDate) -> Option<Day> {
    Day::new(date.day() as u8)
}

// Creates Day value in a const context.
#[macro_export]
macro_rules! day {
    ($day:expr) => {{
        const _ASSERT: () = assert!(
            $day >= $crate::cli::date::MIN_DAY && $day <= $crate::cli::date::MAX_DAY,
            "invalid day number, expecting a value between 1 and 25"
        );
        $crate::cli::date::Day::new($day)
    }};
}

// Creates AocDate value in a const context.
#[macro_export]
macro_rules! aoc_date {
    ($day:expr, $year:expr) => {{
        const _ASSERT_DAY: () = assert!(
            $day >= $crate::cli::date::MIN_DAY && $day <= $crate::cli::date::MAX_DAY,
            "invalid day number, expecting a value between 1 and 25"
        );
        const _ASSERT_YEAR: () = assert!(
            $year >= $crate::cli::date::MIN_YEAR,
            "invalid year, expecting a value greater than or equal to 2015"
        );
        $crate::cli::date::AocDate::from_day_year(
            $crate::cli::date::Day::new($day),
            $year,
        )
    }};
}