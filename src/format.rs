pub const SECONDS_PER_DAY: u64 = 86_400;
pub const SECONDS_PER_HOUR: u64 = 3_600;
pub const SECONDS_PER_MINUTE: u64 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Breakdown {
    pub total_seconds: u64,
    pub days: u64,
    pub hours: u64,
    pub minutes: u64,
    pub seconds: u64,
}

impl Breakdown {
    pub fn from_seconds(total_seconds: u64) -> Self {
        let days = total_seconds / SECONDS_PER_DAY;
        let remainder = total_seconds % SECONDS_PER_DAY;
        let hours = remainder / SECONDS_PER_HOUR;
        let remainder = remainder % SECONDS_PER_HOUR;
        let minutes = remainder / SECONDS_PER_MINUTE;
        let seconds = remainder % SECONDS_PER_MINUTE;
        Self { total_seconds, days, hours, minutes, seconds }
    }

    pub fn compact(&self) -> String {
        if self.days > 0 {
            format!("{}d {}h {}m", self.days, self.hours, self.minutes)
        } else if self.hours > 0 {
            format!("{}h {}m", self.hours, self.minutes)
        } else {
            format!("{}m", self.minutes)
        }
    }

    pub fn csv_header() -> &'static str {
        "total_seconds,days,hours,minutes,seconds"
    }

    pub fn to_csv_row(&self) -> String {
        format!(
            "{},{},{},{},{}",
            self.total_seconds, self.days, self.hours, self.minutes, self.seconds
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_down_days_hours_minutes() {
        let value = Breakdown::from_seconds(93_784);
        assert_eq!((value.days, value.hours, value.minutes, value.seconds), (1, 2, 3, 4));
    }

    #[test]
    fn compacts_days() {
        assert_eq!(Breakdown::from_seconds(93_784).compact(), "1d 2h 3m");
    }

    #[test]
    fn compacts_hours_and_minutes() {
        assert_eq!(Breakdown::from_seconds(3_661).compact(), "1h 1m");
    }

    #[test]
    fn compacts_sub_hour_values() {
        assert_eq!(Breakdown::from_seconds(59).compact(), "0m");
    }

    #[test]
    fn renders_csv_row() {
        assert_eq!(Breakdown::from_seconds(61).to_csv_row(), "61,0,0,1,1");
    }
}
