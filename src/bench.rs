use anyhow::{Result, ensure};
use serde::Serialize;

#[derive(Serialize)]
pub struct Timing {
    pub baseline_seconds: f64,
    pub candidate_seconds: f64,
    pub speedup: f64,
    pub improvement_percent: f64,
    pub baseline_mad_percent: f64,
    pub pairs_improved: usize,
    pub runs_per_revision: usize,
    pub warmups_per_revision: usize,
    pub samples_seconds: Samples,
}

#[derive(Default, Serialize)]
pub struct Samples {
    baseline: Vec<f64>,
    candidate: Vec<f64>,
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let mid = values.len() / 2;
    if values.len() % 2 != 0 {
        values[mid]
    } else {
        (values[mid - 1] + values[mid]) / 2.0
    }
}

pub fn measure(
    runs: usize,
    warmups: usize,
    mut sample: impl FnMut(bool) -> Result<f64>,
) -> Result<Timing> {
    ensure!(runs >= 3, "at least three timed pairs are required");
    let mut samples = Samples::default();
    for pair in 0..runs + warmups {
        for candidate in [pair % 2 != 0, pair % 2 == 0] {
            let elapsed = sample(candidate)?;
            ensure!(
                elapsed.is_finite() && elapsed > 0.0,
                "invalid measured wall time"
            );
            if pair >= warmups {
                if candidate {
                    samples.candidate.push(elapsed);
                } else {
                    samples.baseline.push(elapsed);
                }
            }
        }
    }
    let baseline = median(samples.baseline.clone());
    let candidate = median(samples.candidate.clone());
    let paired: Vec<f64> = samples
        .baseline
        .iter()
        .zip(&samples.candidate)
        .map(|(a, b)| 100.0 * (1.0 - b / a))
        .collect();
    let pairs_improved = paired.iter().filter(|percent| **percent > 0.0).count();
    let deviation = median(
        samples
            .baseline
            .iter()
            .map(|time| (time - baseline).abs())
            .collect(),
    );
    Ok(Timing {
        baseline_seconds: baseline,
        candidate_seconds: candidate,
        speedup: baseline / candidate,
        improvement_percent: median(paired),
        baseline_mad_percent: 100.0 * deviation / baseline,
        pairs_improved,
        runs_per_revision: runs,
        warmups_per_revision: warmups,
        samples_seconds: samples,
    })
}
