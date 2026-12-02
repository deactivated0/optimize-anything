use crate::work;
use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::time::Duration;

#[derive(Clone, Copy, Serialize, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Runtime {
    Python,
    Node,
}

#[derive(Serialize)]
pub struct Hotspot {
    file: String,
    line: u64,
    function: String,
    self_seconds: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    calls: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inclusive_seconds: Option<f64>,
}

#[derive(Serialize)]
pub struct Profile {
    runtime: Runtime,
    wall_seconds: f64,
    hotspots: Vec<Hotspot>,
}

fn python(root: &Path, stdout: &[u8]) -> Result<Vec<Hotspot>> {
    let read = String::from_utf8_lossy(stdout);
    let mut lines = read
        .lines()
        .rev()
        .take_while(|line| !line.contains("ncalls  tottime"));
    let row = Regex::new(r"^\s*(\d+)(?:/\d+)?\s+(\d+\.\d+)\s+\S+\s+(\d+\.\d+)\s+\S+\s+(.+)$")?;
    let at = Regex::new(r"^(.*):(\d+)\((.*)\)$")?;
    ensure!(
        read.contains("ncalls  tottime"),
        "cProfile table is missing"
    );
    let mut items = Vec::new();
    for line in &mut lines {
        let Some(m) = row.captures(line) else {
            continue;
        };
        let (file, line, function) = if let Some(label) = at.captures(&m[4]) {
            let path = Path::new(&label[1]);
            (
                path.strip_prefix(root)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .into_owned(),
                label[2].parse()?,
                label[3].to_owned(),
            )
        } else {
            (String::new(), 0, m[4].to_owned())
        };
        items.push(Hotspot {
            file,
            line,
            function,
            self_seconds: m[2].parse()?,
            calls: Some(m[1].parse()?),
            inclusive_seconds: Some(m[3].parse()?),
        });
    }
    Ok(items)
}

fn node(profile: &[u8]) -> Result<Vec<Hotspot>> {
    let document: Value = serde_json::from_slice(profile)?;
    let ids = document["samples"]
        .as_array()
        .context("profile is missing samples")?;
    let durations = document["timeDeltas"]
        .as_array()
        .context("profile is missing time deltas")?;
    ensure!(
        ids.len() == durations.len(),
        "sample count and time deltas differ"
    );
    let mut samples = BTreeMap::<u64, f64>::new();
    for (id, delta) in ids.iter().zip(durations) {
        *samples
            .entry(id.as_u64().context("invalid sample id")?)
            .or_default() += delta.as_f64().context("invalid time delta")?;
    }
    let mut frames = BTreeMap::<_, f64>::new();
    for node in document["nodes"]
        .as_array()
        .context("profile is missing frames")?
    {
        let frame = &node["callFrame"];
        let file = frame["url"].as_str().unwrap_or_default();
        let elapsed = samples
            .get(&node["id"].as_u64().context("invalid frame id")?)
            .copied()
            .unwrap_or_default();
        if file.is_empty() || elapsed <= 0.0 {
            continue;
        }
        let line = frame["lineNumber"]
            .as_u64()
            .map_or(0, |n| n.saturating_add(1));
        let name = frame["functionName"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("(anonymous)");
        *frames
            .entry((file.to_owned(), line, name.to_owned()))
            .or_default() += elapsed;
    }
    Ok(frames
        .into_iter()
        .map(|((file, line, function), micros)| Hotspot {
            file,
            line,
            function,
            self_seconds: micros / 1_000_000.0,
            calls: None,
            inclusive_seconds: None,
        })
        .collect())
}

pub fn collect(
    root: &Path,
    runtime: Runtime,
    executable: Option<OsString>,
    workload: Vec<OsString>,
    timeout: Duration,
    top: usize,
) -> Result<Profile> {
    let dir = tempfile::tempdir()?;
    let filename = "target.cpuprofile";
    let (default, flags): (&str, work::Args) = match runtime {
        Runtime::Python => (
            "python3",
            ["-m", "cProfile", "-s", "time"]
                .into_iter()
                .map(Into::into)
                .collect(),
        ),
        Runtime::Node => (
            "node",
            vec![
                "--cpu-prof".into(),
                format!("--cpu-prof-dir={}", dir.path().display()).into(),
                format!("--cpu-prof-name={filename}").into(),
            ],
        ),
    };
    let command: work::Args = [executable.unwrap_or_else(|| default.into())]
        .into_iter()
        .chain(flags)
        .chain(workload)
        .collect();
    let run = work::run(root, &command, timeout, None)?.require("profiled workload")?;
    let mut hotspots = match runtime {
        Runtime::Python => python(root, &run.stdout)?,
        Runtime::Node => node(
            &fs::read(dir.path().join(filename))
                .context("runtime exited before writing a CPU profile")?,
        )?,
    };
    hotspots.sort_by(|a, b| {
        b.self_seconds
            .total_cmp(&a.self_seconds)
            .then_with(|| a.file.cmp(&b.file))
            .then_with(|| a.line.cmp(&b.line))
    });
    hotspots.truncate(top);
    Ok(Profile {
        runtime,
        wall_seconds: run.seconds,
        hotspots,
    })
}
