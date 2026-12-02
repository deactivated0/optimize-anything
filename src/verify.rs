use crate::{audit, bench, size, work};
use anyhow::{Context, Result, bail, ensure};
use bigdecimal::BigDecimal;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::time::Duration;

pub struct Checks {
    pub prepare: Option<work::Args>,
    pub command: work::Args,
    pub count: Option<Regex>,
    pub timeout: Duration,
}

pub enum CheckResult {
    Passed(Option<u64>),
    Rejected(String),
}

impl Checks {
    fn run(&self, root: &Path, minimum: Option<u64>) -> Result<CheckResult> {
        if let Some(prepare) = &self.prepare {
            work::run(root, prepare, self.timeout, None)?.require("preparation")?;
        }
        let test = work::run(root, &self.command, self.timeout, None)?;
        if !test.status.success() {
            return Ok(CheckResult::Rejected(format!(
                "check failed ({}): {}",
                test.status,
                test.diagnostic()
            )));
        }
        let Some(pattern) = &self.count else {
            return Ok(CheckResult::Passed(None));
        };
        let mut output = test.stdout;
        output.push(b'\n');
        output.extend(test.stderr);
        let output = String::from_utf8_lossy(&output);
        let mut found = pattern.captures_iter(&output);
        let count = found
            .next()
            .and_then(|m| m.get(1))
            .and_then(|m| m.as_str().parse::<u64>().ok());
        let Some(count) = count.filter(|count| *count > 0 && found.next().is_none()) else {
            return Ok(CheckResult::Rejected(
                "check must report exactly one positive test count".into(),
            ));
        };
        if let Some(minimum) = minimum {
            if count < minimum {
                return Ok(CheckResult::Rejected(format!(
                    "test count fell from {minimum} to {count}"
                )));
            }
        }
        Ok(CheckResult::Passed(Some(count)))
    }
}

#[derive(Clone, Copy, clap::ValueEnum)]
pub enum OutputMode {
    Bytes,
    Json,
}

fn equal_json(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => {
            match (
                BigDecimal::from_str(a.as_str()),
                BigDecimal::from_str(b.as_str()),
            ) {
                (Ok(a), Ok(b)) => a == b,
                _ => a == b,
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal_json(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(k, a)| b.get(k).is_some_and(|b| equal_json(a, b)))
        }
        _ => left == right,
    }
}

enum Observation {
    Bytes(Vec<u8>),
    Json(Value),
}

impl Observation {
    fn new(bytes: Vec<u8>, mode: OutputMode) -> Result<Self> {
        Ok(match mode {
            OutputMode::Bytes => Self::Bytes(bytes),
            OutputMode::Json => Self::Json(
                serde_json::from_slice(&bytes)
                    .context("workload stdout must be one valid JSON value")?,
            ),
        })
    }

    fn equivalent(&self, other: Self) -> bool {
        match (self, other) {
            (Self::Bytes(a), Self::Bytes(b)) => *a == b,
            (Self::Json(a), Self::Json(b)) => equal_json(a, &b),
            _ => false,
        }
    }
}

#[derive(Debug)]
struct Rejected(String);
impl std::fmt::Display for Rejected {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Rejected {}

pub struct GateOptions {
    pub checks: Checks,
    pub compare: Vec<work::Args>,
    pub workload: Option<work::Args>,
    pub output_mode: OutputMode,
    pub size: Option<PathBuf>,
    pub min_speedup: Option<f64>,
    pub min_bytes: Option<u64>,
    pub runs: usize,
    pub warmups: usize,
}

#[derive(Serialize)]
pub struct Gate {
    baseline: String,
    candidate: String,
    pub accepted: bool,
    reason: Option<String>,
    test_count: BTreeMap<&'static str, Option<u64>>,
    benchmarks: Option<bench::Timing>,
    size: Option<Footprint>,
}

#[derive(Serialize)]
struct Footprint {
    path: PathBuf,
    baseline_bytes: u64,
    candidate_bytes: u64,
    bytes_saved: i128,
}

impl Gate {
    pub fn markdown(&self) -> String {
        let decision = if self.accepted {
            "Accepted"
        } else {
            "Rejected"
        };
        let mut text = format!(
            "# Optimization report\n\n**Decision** {decision}\n\n**Baseline** `{}`  \n**Candidate** `{}`\n",
            self.baseline, self.candidate
        );
        if let Some(reason) = &self.reason {
            text.push_str(&format!("\n{reason}\n"));
        }
        if let Some(Some(count)) = self.test_count.get("baseline") {
            let candidate = self
                .test_count
                .get("candidate")
                .copied()
                .flatten()
                .map_or_else(|| "failed".into(), |n| n.to_string());
            text.push_str(&format!("\n**Reported tests** {count} → {candidate}\n"));
        }
        if self.benchmarks.is_some() || self.size.is_some() {
            text.push_str(
                "\n| Metric | Baseline | Candidate | Change |\n| --- | ---: | ---: | ---: |\n",
            );
        }
        if let Some(t) = &self.benchmarks {
            text.push_str(&format!(
                "| Median wall time | {:.2} ms | {:.2} ms | {:.2}× |\n",
                1000.0 * t.baseline_seconds,
                1000.0 * t.candidate_seconds,
                t.speedup
            ));
        }
        if let Some(s) = &self.size {
            text.push_str(&format!(
                "| Footprint | {} B | {} B | {} B saved |\n",
                s.baseline_bytes, s.candidate_bytes, s.bytes_saved
            ));
        }
        if let Some(t) = &self.benchmarks {
            text.push_str(&format!("\nMedian paired reduction was {:.2}% over {} timed pairs. Baseline median absolute deviation was {:.2}%.\n", t.improvement_percent, t.runs_per_revision, t.baseline_mad_percent));
        }
        text
    }
}

fn observe(
    root: &Path,
    command: &[std::ffi::OsString],
    opts: &GateOptions,
    candidate: bool,
) -> Result<(Observation, f64)> {
    let result = work::run(root, command, opts.checks.timeout, None)?;
    if !result.status.success() {
        let label = if candidate { "candidate" } else { "baseline" };
        return Err(Rejected(format!(
            "{label} workload failed ({}): {}",
            result.status,
            result.diagnostic()
        ))
        .into());
    }
    let observation = Observation::new(result.stdout, opts.output_mode)
        .map_err(|error| Rejected(error.to_string()))?;
    Ok((observation, result.seconds))
}

fn compare(expected: &Observation, observed: Observation) -> Result<()> {
    if !expected.equivalent(observed) {
        return Err(Rejected("workload stdout differs from the baseline".into()).into());
    }
    Ok(())
}

pub fn gate(root: &Path, base: &str, candidate: &str, opts: &GateOptions) -> Result<Gate> {
    let mut report = Gate {
        baseline: base.into(),
        candidate: candidate.into(),
        accepted: false,
        reason: None,
        test_count: BTreeMap::new(),
        benchmarks: None,
        size: None,
    };
    let result = (|| -> Result<()> {
        let baseline = work::Snapshot::new(root, base)?;
        let proposed = work::Snapshot::new(root, candidate)?;
        let mut minimum = None;
        for (label, snapshot) in [("baseline", &baseline), ("candidate", &proposed)] {
            match opts.checks.run(&snapshot.path, minimum)? {
                CheckResult::Passed(count) => {
                    report.test_count.insert(label, count);
                    minimum = count;
                }
                CheckResult::Rejected(reason) => {
                    return Err(Rejected(format!("{label}: {reason}")).into());
                }
            }
        }
        for command in &opts.compare {
            let (expected, _) = observe(&baseline.path, command, opts, false)?;
            compare(&expected, observe(&proposed.path, command, opts, true)?.0)?;
        }
        if let Some(command) = &opts.workload {
            let (expected, _) = observe(&baseline.path, command, opts, false)?;
            report.benchmarks = Some(bench::measure(opts.runs, opts.warmups, |candidate| {
                let path = if candidate {
                    &proposed.path
                } else {
                    &baseline.path
                };
                let (observed, elapsed) = observe(path, command, opts, candidate)?;
                compare(&expected, observed)?;
                Ok(elapsed)
            })?);
        }
        if let Some(path) = &opts.size {
            let before = size::summarize(&baseline.path, path, false, false)?.bytes;
            let after = size::summarize(&proposed.path, path, false, false)?.bytes;
            report.size = Some(Footprint {
                path: path.clone(),
                baseline_bytes: before,
                candidate_bytes: after,
                bytes_saved: i128::from(before) - i128::from(after),
            });
        }
        if let (Some(minimum), Some(t)) = (opts.min_speedup, &report.benchmarks) {
            if t.improvement_percent < minimum {
                return Err(
                    Rejected(format!("paired runtime reduction is below {minimum}%")).into(),
                );
            }
        }
        if let (Some(minimum), Some(size)) = (opts.min_bytes, &report.size) {
            if size.bytes_saved < i128::from(minimum) {
                return Err(
                    Rejected(format!("footprint reduction is below {minimum} bytes")).into(),
                );
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => report.accepted = true,
        Err(err) => report.reason = Some(err.downcast::<Rejected>()?.0),
    }
    Ok(report)
}

struct Pruner<'a> {
    root: &'a Path,
    base: &'a str,
    checks: &'a Checks,
    minimum: Option<u64>,
    accepted: Vec<&'a audit::Candidate>,
    rejected: BTreeMap<String, String>,
    patch: Vec<u8>,
}

impl<'a> Pruner<'a> {
    fn trial(&mut self, batch: &[&'a audit::Candidate]) -> Result<()> {
        let snapshot = work::Snapshot::new(self.root, self.base)?;
        let selected: Vec<_> = self.accepted.iter().chain(batch).copied().collect();
        let changed = audit::remove(&snapshot.path, &selected)?;
        let args: work::Args = [
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--binary",
            "HEAD",
            "--",
        ]
        .into_iter()
        .map(Into::into)
        .chain(changed.into_iter().map(PathBuf::into_os_string))
        .collect();
        let patch = work::git(&snapshot.path, args)?;
        let result = self.checks.run(&snapshot.path, self.minimum)?;
        drop(snapshot);
        match result {
            CheckResult::Passed(_) => {
                self.patch = patch;
                self.accepted.extend(batch);
            }
            CheckResult::Rejected(reason) if batch.len() == 1 => {
                self.rejected.insert(batch[0].id.clone(), reason);
            }
            CheckResult::Rejected(_) => {
                let (left, right) = batch.split_at(batch.len() / 2);
                self.trial(left)?;
                self.trial(right)?;
            }
        }
        Ok(())
    }
}

pub fn prune(
    root: &Path,
    base: &str,
    checks: &Checks,
    ids: &[String],
    limit: usize,
    batch_size: usize,
    path: &Path,
) -> Result<Value> {
    ensure!(!path.exists(), "patch already exists: {}", path.display());
    let baseline = work::Snapshot::new(root, base)?;
    let inventory = audit::scan(&baseline.path)?;
    let available: BTreeMap<_, _> = inventory
        .private_functions
        .iter()
        .filter(|row| row.auto_eligible)
        .map(|row| (row.id.as_str(), row))
        .collect();
    let selected = if ids.is_empty() {
        inventory
            .private_functions
            .iter()
            .filter(|row| row.auto_eligible)
            .take(limit)
            .collect()
    } else {
        let mut seen = BTreeSet::new();
        ids.iter()
            .filter(|id| seen.insert(*id))
            .map(|id| {
                available
                    .get(id.as_str())
                    .copied()
                    .with_context(|| format!("ineligible candidate: {id}"))
            })
            .collect::<Result<Vec<_>>>()?
    };
    let minimum = match checks.run(&baseline.path, None)? {
        CheckResult::Passed(count) => count,
        CheckResult::Rejected(reason) => bail!("baseline: {reason}"),
    };
    drop(baseline);
    let mut pruner = Pruner {
        root,
        base,
        checks,
        minimum,
        accepted: Vec::new(),
        rejected: BTreeMap::new(),
        patch: Vec::new(),
    };
    for batch in selected.chunks(batch_size) {
        pruner.trial(batch)?;
    }
    let output = if pruner.patch.is_empty() {
        None
    } else {
        OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(path)?
            .write_all(&pruner.patch)?;
        Some(path)
    };
    Ok(json!({
        "baseline": base, "baseline_test_count": minimum,
        "accepted": pruner.accepted.iter().map(|item| &item.id).collect::<Vec<_>>(),
        "rejected": pruner.rejected,
        "lines_removed": pruner.accepted.iter().map(|item| item.lines).sum::<usize>(),
        "patch": output,
    }))
}

pub fn replay(
    root: &Path,
    command: &[std::ffi::OsString],
    cases: &Path,
    timeout: Duration,
) -> Result<Value> {
    let file = work::within(root, cases)?;
    let mut outcomes = Vec::new();
    for (index, line) in fs::read_to_string(file)?.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let input: Value = serde_json::from_str(line)
            .with_context(|| format!("invalid case on line {}", index + 1))?;
        let mut encoded = serde_json::to_vec(&input)?;
        encoded.push(b'\n');
        let result = work::run(root, command, timeout, Some(&encoded))?;
        let outcome = if result.status.success() {
            let value: Value = serde_json::from_slice(&result.stdout)
                .with_context(|| format!("case {} must emit a single JSON value", index + 1))?;
            json!({"return": value})
        } else {
            json!({"exit_code": result.status.code(), "stderr": String::from_utf8_lossy(&result.stderr)})
        };
        outcomes.push(outcome);
    }
    ensure!(!outcomes.is_empty(), "cases file contains no inputs");
    Ok(json!({"outcomes": outcomes}))
}
