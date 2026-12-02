use anyhow::{Context, Result, ensure};
use clap::Parser;
use optimize_anything::work;
use serde::Serialize;
use serde_json::Value;
use std::ffi::{OsStr, OsString};
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const BASELINE_SOURCE: &str = include_str!("../../benchmarks/fixtures/bloated-catalog/catalog.rs");
const TEST_SOURCE: &str = include_str!("../../benchmarks/fixtures/bloated-catalog/checks.rs");
const CHECK_COUNT: &str = r"(?m)^test result: ok\. (\d+) passed;";
const BUILD: &str = "rustc --edition=2024 -Awarnings -C opt-level=3 catalog.rs -o catalog\n";
const CHECKS: &str =
    "set -e\nrustc --edition=2024 -Awarnings --test checks.rs -o catalog-tests\n./catalog-tests\n";
const OPTIMIZED_LOOKUP: &str = r#"pub(crate) fn lookup_all(rows: &[(u32, u32)], queries: &[u32]) -> Vec<Option<u32>> {
    let mut first_prices = std::collections::HashMap::with_capacity(rows.len());
    for &(id, price) in rows {
        first_prices.entry(id).or_insert(price);
    }
    queries.iter().map(|id| first_prices.get(id).copied()).collect()
}
"#;

#[derive(Parser)]
#[command(
    about = "Measure dead code cleanup and verified lookup optimization in a bloated catalog"
)]
struct Options {
    #[arg(long)]
    cli: Option<PathBuf>,
    #[arg(long, default_value_t = 11, value_parser = clap::value_parser!(u16).range(3..=100))]
    runs: u16,
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u16).range(..=100))]
    warmups: u16,
    #[arg(long)]
    output: Option<PathBuf>,
    #[arg(long)]
    chart: Option<PathBuf>,
}

#[derive(Serialize)]
struct SourceSize {
    lines: usize,
    bytes: usize,
}

impl SourceSize {
    fn read(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)?;
        Ok(Self {
            lines: text.lines().count(),
            bytes: text.len(),
        })
    }
}

#[derive(Serialize)]
struct Report {
    workload: &'static str,
    catalog_rows: u32,
    queries: u32,
    rustc: String,
    cpu: String,
    os: &'static str,
    architecture: &'static str,
    before: SourceSize,
    after_prune: SourceSize,
    after_optimization: SourceSize,
    functions_removed: usize,
    prune: Value,
    prune_verification: Value,
    optimization_gate: Value,
}

fn cli(
    root: &Path,
    exe: &Path,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
) -> Result<Value> {
    let call: work::Args = std::iter::once(exe.as_os_str().to_owned())
        .chain(args.into_iter().map(|arg| arg.as_ref().to_owned()))
        .collect();
    let result = work::run(root, &call, Duration::from_secs(240), None)?;
    let report: Value = serde_json::from_slice(&result.stdout)
        .with_context(|| format!("benchmark command failed: {}", result.diagnostic()))?;
    ensure!(
        result.status.success(),
        "benchmark command rejected: {report}"
    );
    Ok(report)
}

fn commit(root: &Path, subject: &str) -> Result<String> {
    work::git(root, ["add", "--all"])?;
    work::git(root, ["commit", "-qm", subject])?;
    work::revision(root, "HEAD")
}

fn gate(
    root: &Path,
    exe: &Path,
    base: &str,
    candidate: &str,
    options: Option<&Options>,
) -> Result<Value> {
    let runs = options.map(|o| o.runs.to_string());
    let warmups = options.map(|o| o.warmups.to_string());
    let mut args = vec![
        "gate",
        base,
        candidate,
        "--prepare",
        "sh build.sh",
        "--check",
        "sh check.sh",
        "--check-count",
        CHECK_COUNT,
        "--compare",
        "./catalog small",
        "--compare",
        "./catalog empty",
        "--compare",
        "./catalog duplicates",
        "--size",
        "catalog.rs",
        "--min-bytes",
        "1",
    ];
    match (&runs, &warmups) {
        (Some(runs), Some(warmups)) => {
            args.extend([
                "--run",
                "./catalog standard",
                "--runs",
                runs,
                "--warmup",
                warmups,
            ]);
        }
        _ => args.extend(["--compare", "./catalog standard"]),
    }
    cli(root, exe, args)
}

fn cpu_model() -> String {
    fs::read_to_string("/proc/cpuinfo")
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(key, _)| key.trim() == "model name")
        .map_or_else(
            || std::env::consts::ARCH.to_owned(),
            |(_, value)| value.trim().to_owned(),
        )
}

fn experiment(options: &Options) -> Result<Report> {
    let binary = format!("optimize-anything{}", std::env::consts::EXE_SUFFIX);
    let exe = match &options.cli {
        Some(path) => path.canonicalize()?,
        None => std::env::current_exe()?.with_file_name(binary),
    };
    ensure!(
        exe.is_file(),
        "build both binaries with cargo build --release --bins or pass --cli"
    );
    let temp = tempfile::tempdir()?;
    let root = temp.path().join("fixture");
    fs::create_dir(&root)?;
    work::git(&root, ["init", "-q", "-b", "main"])?;
    for (key, value) in [
        ("user.name", "Benchmark"),
        ("user.email", "benchmark@example.invalid"),
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
    ] {
        work::git(&root, ["config", key, value])?;
    }
    let source_path = root.join("catalog.rs");
    fs::write(&source_path, BASELINE_SOURCE)?;
    fs::write(root.join("checks.rs"), TEST_SOURCE)?;
    fs::write(root.join("build.sh"), BUILD)?;
    fs::write(root.join("check.sh"), CHECKS)?;
    let base = commit(&root, "Add deliberately bloated catalog")?;
    let before = SourceSize::read(&source_path)?;

    eprintln!("Testing automatic cleanup");
    let patch = temp.path().join("cleanup.patch");
    let mut prune = cli(
        &root,
        &exe,
        [
            OsStr::new("prune"),
            OsStr::new("--check"),
            OsStr::new("sh check.sh"),
            OsStr::new("--check-count"),
            OsStr::new(CHECK_COUNT),
            OsStr::new("--limit"),
            OsStr::new("64"),
            OsStr::new("--patch"),
            patch.as_os_str(),
        ],
    )?;
    let functions_removed = prune["accepted"]
        .as_array()
        .context("missing accepted functions")?
        .len();
    ensure!(
        functions_removed == 40,
        "expected to remove the 40 seeded unused functions"
    );
    if let Some(fields) = prune.as_object_mut() {
        fields.remove("patch");
    }
    work::git(
        &root,
        [
            OsStr::new("apply"),
            OsStr::new("--check"),
            patch.as_os_str(),
        ],
    )?;
    work::git(&root, [OsStr::new("apply"), patch.as_os_str()])?;
    let after_prune = SourceSize::read(&source_path)?;
    ensure!(
        prune["lines_removed"].as_u64() == Some((before.lines - after_prune.lines) as u64),
        "reported removed lines disagree with the applied patch"
    );
    let cleaned = commit(&root, "Apply test-checked cleanup patch")?;
    let prune_verification = gate(&root, &exe, &base, &cleaned, None)?;

    eprintln!("Benchmarking the indexed candidate");
    let pruned_text = fs::read_to_string(&source_path)?;
    let lookup_start = pruned_text
        .find("// Deliberately wasteful baseline.")
        .context("missing baseline lookup")?;
    let lookup_end = pruned_text
        .find("pub(crate) fn catalog(")
        .context("missing catalog fixture")?;
    ensure!(lookup_start < lookup_end, "invalid fixture lookup range");
    let candidate = format!(
        "{}{}\n{}",
        &pruned_text[..lookup_start],
        OPTIMIZED_LOOKUP,
        &pruned_text[lookup_end..]
    );
    fs::write(&source_path, candidate.trim_end().to_owned() + "\n")?;
    let after_optimization = SourceSize::read(&source_path)?;
    let proposed = commit(&root, "Index first catalog prices")?;
    let optimization_gate = gate(&root, &exe, &base, &proposed, Some(options))?;
    let rustc = work::run(
        &root,
        &[OsString::from("rustc"), OsString::from("--version")],
        Duration::from_secs(15),
        None,
    )?
    .require("Rust version")?;
    Ok(Report {
        workload: "Deliberately bloated Rust catalog",
        catalog_rows: 24_000,
        queries: 30_000,
        rustc: String::from_utf8(rustc.stdout)?.trim().into(),
        cpu: cpu_model(),
        os: std::env::consts::OS,
        architecture: std::env::consts::ARCH,
        before,
        after_prune,
        after_optimization,
        functions_removed,
        prune,
        prune_verification,
        optimization_gate,
    })
}

fn chart(report: &Report) -> Result<String> {
    let timing = &report.optimization_gate["benchmarks"];
    let before_ms = timing["baseline_seconds"]
        .as_f64()
        .context("missing baseline timing")?
        * 1000.0;
    let after_ms = timing["candidate_seconds"]
        .as_f64()
        .context("missing candidate timing")?
        * 1000.0;
    let bytes_reduced =
        100.0 * (1.0 - report.after_prune.bytes as f64 / report.before.bytes as f64);
    let mut image = String::from(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="940" height="438" viewBox="0 0 940 438" role="img" aria-labelledby="title desc">
<title id="title">Bloated Rust catalog benchmark</title>
<desc id="desc">Source lines before and after automatic cleanup, and wall times before and after a separate lookup rewrite.</desc>
<defs><pattern id="paper" width="91" height="56" patternUnits="userSpaceOnUse"><path d="M4 12h3m64 16h4m-43 9h2m51-31h3m-37 24h2m-46 18h4m54-5h3" fill="none" stroke="#694624" stroke-opacity=".21" stroke-width="1"/></pattern><pattern id="ink" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M-2 6l8-8M3 8l5-5" stroke="#efcca0" stroke-width="1" stroke-opacity=".22"/></pattern></defs>
<rect width="940" height="438" fill="#eed5a8"/>
<rect width="940" height="438" fill="url(#paper)"/>
<rect x="14" y="14" width="912" height="410" fill="none" stroke="#5f3f26" stroke-width="1.5"/>
<g fill="#2f2116" font-family="Georgia, serif">
<text x="43" y="65" font-size="36" font-weight="bold">Cut the dead code. Index the lookup.</text>
<text x="44" y="96" font-size="17">One Rust file · 24,000 catalog rows · 30,000 queries</text>
<text x="44" y="149" font-size="24" font-weight="bold">Source file</text>
<text x="494" y="149" font-size="24" font-weight="bold">Process wall time</text>
</g>
<path d="M467 126v231M43 372h853" stroke="#967451" stroke-opacity=".7"/>
"##,
    );
    for (column, label, y, ratio, value) in [
        (
            44,
            "Before",
            190,
            1.0,
            format!("{} lines", report.before.lines),
        ),
        (
            44,
            "After prune",
            270,
            report.after_prune.lines as f64 / report.before.lines as f64,
            format!("{} lines", report.after_prune.lines),
        ),
        (
            494,
            "Before",
            190,
            before_ms / before_ms.max(after_ms),
            format!("{before_ms:.2} ms"),
        ),
        (
            494,
            "After indexing",
            270,
            after_ms / before_ms.max(after_ms),
            format!("{after_ms:.2} ms"),
        ),
    ] {
        let width = 350.0 * ratio;
        writeln!(
            image,
            r##"<text x="{column}" y="{y}" fill="#613c25" font-family="monospace" font-size="15">{label}</text>
<rect x="{column}" y="{}" width="350" height="17" fill="#a67c52" opacity=".24"/>
<rect x="{column}" y="{}" width="{width:.1}" height="17" fill="#704528"/>
<rect x="{column}" y="{}" width="{width:.1}" height="17" fill="url(#ink)"/>
<text x="{column}" y="{}" fill="#302116" font-family="monospace" font-size="17" font-weight="bold">{value}</text>"##,
            y + 12,
            y + 12,
            y + 12,
            y + 52
        )?;
    }
    writeln!(
        image,
        r##"<text x="44" y="400" fill="#56341e" font-family="Georgia, serif" font-size="18">{} unused functions removed · {:.1}% fewer source bytes · 5 tests and output checks passed</text></svg>"##,
        report.functions_removed, bytes_reduced
    )?;
    Ok(image)
}

fn main() -> Result<()> {
    let options = Options::parse();
    let data = experiment(&options)?;
    let json = serde_json::to_string_pretty(&data)? + "\n";
    if let Some(path) = options.output {
        fs::write(path, json)?;
    } else {
        print!("{json}");
    }
    if let Some(path) = options.chart {
        fs::write(path, chart(&data)?)?;
    }
    Ok(())
}
