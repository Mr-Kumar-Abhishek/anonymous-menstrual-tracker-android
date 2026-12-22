use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};

/// Mandatory non-medical disclaimer required by Google Play Health Apps policy.
pub const NON_MEDICAL_DISCLAIMER: &str =
    "Informational estimates only. Not a medical device, diagnosis, or contraceptive method. Consult a healthcare professional for medical advice.";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlowLevel {
    Spotting,
    Light,
    Medium,
    Heavy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Symptom {
    Cramps,
    Headache,
    Fatigue,
    Bloating,
    Backache,
    Nausea,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mood {
    Calm,
    Happy,
    Anxious,
    Irritable,
    Low,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CycleEntry {
    pub date: NaiveDate,
    pub flow: FlowLevel,
    #[serde(default)]
    pub symptoms: Vec<Symptom>,
    #[serde(default)]
    pub mood: Option<Mood>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CycleStats {
    pub total_entries: usize,
    pub recorded_periods: usize,
    pub average_cycle_days: i64,
    pub average_period_days: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CyclePrediction {
    pub next_period_start: NaiveDate,
    pub next_period_end: NaiveDate,
    pub estimated_ovulation: NaiveDate,
    pub fertile_window_start: NaiveDate,
    pub fertile_window_end: NaiveDate,
    pub average_cycle_days: i64,
    pub disclaimer: String,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CycleLog {
    pub entries: Vec<CycleEntry>,
}

impl CycleLog {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Inserts or replaces an entry for `entry.date`, keeping entries sorted chronologically.
    pub fn log_entry(&mut self, entry: CycleEntry) {
        if let Some(existing) = self.entries.iter_mut().find(|e| e.date == entry.date) {
            *existing = entry;
        } else {
            self.entries.push(entry);
            self.entries.sort_by_key(|e| e.date);
        }
    }

    pub fn delete_entry(&mut self, date: NaiveDate) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.date != date);
        self.entries.len() < before
    }

    /// Irreversibly clears all entries in memory (Panic Wipe).
    pub fn wipe(&mut self) {
        for e in &mut self.entries {
            e.notes.clear();
            e.symptoms.clear();
        }
        self.entries.clear();
    }

    /// Groups consecutive flow days (gap <= 2 days) into `(start_date, length_days)` periods.
    pub fn period_runs(&self) -> Vec<(NaiveDate, i64)> {
        if self.entries.is_empty() {
            return Vec::new();
        }
        let mut sorted_dates: Vec<NaiveDate> = self.entries.iter().map(|e| e.date).collect();
        sorted_dates.sort();
        sorted_dates.dedup();

        let mut runs: Vec<(NaiveDate, NaiveDate)> = Vec::new();
        for d in sorted_dates {
            match runs.last_mut() {
                Some((_, end)) if (d - *end).num_days() <= 2 => {
                    *end = d;
                }
                _ => runs.push((d, d)),
            }
        }

        runs.into_iter()
            .map(|(start, end)| (start, (end - start).num_days() + 1))
            .collect()
    }

    pub fn compute_stats(&self) -> CycleStats {
        let runs = self.period_runs();
        let avg_period = if runs.is_empty() {
            5
        } else {
            let sum: i64 = runs.iter().map(|(_, len)| *len).sum();
            (sum / runs.len() as i64).clamp(1, 14)
        };

        let avg_cycle = if runs.len() < 2 {
            28
        } else {
            let mut diffs = Vec::new();
            for w in runs.windows(2) {
                let d = (w[1].0 - w[0].0).num_days();
                if (15..=90).contains(&d) {
                    diffs.push(d);
                }
            }
            if diffs.is_empty() {
                28
            } else {
                diffs.iter().sum::<i64>() / diffs.len() as i64
            }
        };

        CycleStats {
            total_entries: self.entries.len(),
            recorded_periods: runs.len(),
            average_cycle_days: avg_cycle,
            average_period_days: avg_period,
        }
    }

    /// Computes next period & fertile window estimates from recorded runs.
    pub fn predict_next(&self) -> Option<CyclePrediction> {
        let runs = self.period_runs();
        let (last_start, _) = runs.last().copied()?;
        let stats = self.compute_stats();

        let next_start = last_start.checked_add_signed(Duration::days(stats.average_cycle_days))?;
        let next_end =
            next_start.checked_add_signed(Duration::days((stats.average_period_days - 1).max(0)))?;
        let ovulation = next_start.checked_sub_signed(Duration::days(14))?;
        let fertile_start = ovulation.checked_sub_signed(Duration::days(4))?;
        let fertile_end = ovulation.checked_add_signed(Duration::days(1))?;

        Some(CyclePrediction {
            next_period_start: next_start,
            next_period_end: next_end,
            estimated_ovulation: ovulation,
            fertile_window_start: fertile_start,
            fertile_window_end: fertile_end,
            average_cycle_days: stats.average_cycle_days,
            disclaimer: NON_MEDICAL_DISCLAIMER.to_string(),
        })
    }
}
