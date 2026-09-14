// crates/tui/src/calendar.rs
use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Timelike, Utc};

/// State for the date+hour picker used in the task wizard's start/end
/// date steps. `picking_hour` toggles (via Tab) between navigating the
/// day grid and adjusting the hour.
#[derive(Clone, Copy)]
pub struct CalendarState {
    pub cursor_date: NaiveDate,
    pub cursor_hour: u32,
    pub picking_hour: bool,
}

impl CalendarState {
    pub fn new(base: NaiveDateTime) -> Self {
        let mut state = Self {
            cursor_date: base.date(),
            cursor_hour: base.time().hour(),
            picking_hour: false,
        };
        state.clamp_to_today();
        state
    }

    pub fn from_option(existing: Option<NaiveDateTime>, fallback: NaiveDateTime) -> Self {
        Self::new(existing.unwrap_or(fallback))
    }

    pub fn shift_day(&mut self, days: i64) {
        if let Some(d) = self.cursor_date.checked_add_signed(Duration::days(days)) {
            self.cursor_date = d;
        }
        self.clamp_to_today();
    }

    pub fn shift_month(&mut self, months: i32) {
        let mut y = self.cursor_date.year();
        let mut m = self.cursor_date.month() as i32 + months;
        while m < 1 {
            m += 12;
            y -= 1;
        }
        while m > 12 {
            m -= 12;
            y += 1;
        }
        let day = self.cursor_date.day();
        let clamped = (1..=day)
            .rev()
            .find_map(|d| NaiveDate::from_ymd_opt(y, m as u32, d));
        if let Some(d) = clamped {
            self.cursor_date = d;
        }
        self.clamp_to_today();
    }

    pub fn shift_hour(&mut self, hours: i32) {
        let h = self.cursor_hour as i32 + hours;
        self.cursor_hour = h.rem_euclid(24) as u32;
    }

    pub fn to_naive_datetime(&self) -> NaiveDateTime {
        NaiveDateTime::new(
            self.cursor_date,
            NaiveTime::from_hms_opt(self.cursor_hour, 0, 0).unwrap(),
        )
    }

    /// Tasks can't be assigned to the past — if a day/month shift lands
    /// before today, snap back to today rather than letting the cursor
    /// go further, so pressing left repeatedly just gets stuck there.
    fn clamp_to_today(&mut self) {
        let today = Utc::now().date_naive();
        if self.cursor_date < today {
            self.cursor_date = today;
        }
    }
}


impl Default for CalendarState {
    fn default() -> Self {
        Self::new(Utc::now().naive_utc())
    }
}

/// Days to render for the currently displayed month, padded with `None`
/// at the front so the first real day lands under the right weekday
/// column (Mon-first week).
pub fn month_grid(year: i32, month: u32) -> Vec<Option<u32>> {
    let first = NaiveDate::from_ymd_opt(year, month, 1).unwrap();
    let lead_blanks = first.weekday().num_days_from_monday() as usize;
    let days_in_month = {
        let next_month = if month == 12 {
            NaiveDate::from_ymd_opt(year + 1, 1, 1)
        } else {
            NaiveDate::from_ymd_opt(year, month + 1, 1)
        }
        .unwrap();
        (next_month - first).num_days() as u32
    };
    let mut cells = vec![None; lead_blanks];
    cells.extend((1..=days_in_month).map(Some));
    cells
}
