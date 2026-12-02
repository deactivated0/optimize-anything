use anyhow::{Context, Result, ensure};
use clap::{Parser, ValueEnum};
use optimize_anything::{bench, size, work};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::ffi::{OsStr, OsString};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const BUILD_TIMEOUT: Duration = Duration::from_secs(240);
const RUN_TIMEOUT: Duration = Duration::from_secs(45);
const DOMAIN: usize = 20011;
const ROWS: usize = 5000;
const QUERIES: usize = 7000;

#[derive(Parser)]
#[command(about = "Benchmark equivalent catalog implementations and an asset bundle")]
struct Options {
    #[arg(long, default_value_t = 11, value_parser = clap::value_parser!(u16).range(3..=100))]
    runs: u16,
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u16).range(..=100))]
    warmups: u16,
    #[arg(long, value_enum, value_delimiter = ',')]
    only: Vec<Language>,
    #[arg(long)]
    output: Option<PathBuf>,
    #[arg(long)]
    chart: Option<PathBuf>,
}

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    Php,
    C,
    Rust,
    Python,
    Fortran,
    Go,
    Bun,
    Zig,
    Goose,
}

const ALL: [Language; 9] = [
    Language::Php,
    Language::C,
    Language::Rust,
    Language::Python,
    Language::Fortran,
    Language::Go,
    Language::Bun,
    Language::Zig,
    Language::Goose,
];

impl Language {
    fn details(self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Self::Php => (
                "PHP",
                "php",
                "php",
                include_str!("../../benchmarks/fixtures/catalog.php"),
            ),
            Self::C => (
                "C",
                "gcc",
                "c",
                include_str!("../../benchmarks/fixtures/catalog.c"),
            ),
            Self::Rust => (
                "Rust",
                "rustc",
                "rs",
                include_str!("../../benchmarks/fixtures/catalog.rs"),
            ),
            Self::Python => (
                "Python",
                "python3",
                "py",
                include_str!("../../benchmarks/fixtures/catalog.py"),
            ),
            Self::Fortran => (
                "Fortran",
                "gfortran",
                "f90",
                include_str!("../../benchmarks/fixtures/catalog.f90"),
            ),
            Self::Go => (
                "Go",
                "go",
                "go",
                include_str!("../../benchmarks/fixtures/catalog.go"),
            ),
            Self::Bun => (
                "TypeScript (Bun)",
                "bun",
                "ts",
                include_str!("../../benchmarks/fixtures/catalog.ts"),
            ),
            Self::Zig => (
                "Zig",
                "zig",
                "zig",
                include_str!("../../benchmarks/fixtures/catalog.zig"),
            ),
            Self::Goose => (
                "Goose",
                "goose",
                "goose",
                include_str!("../../benchmarks/fixtures/catalog.goose"),
            ),
        }
    }

    fn workload(self, dir: &Path, indexed: bool) -> Result<Workload> {
        let (_, tool, extension, template) = self.details();
        let source = dir.join(format!("catalog.{extension}"));
        let marker = "= 0 ==";
        ensure!(
            template.matches(marker).count() == 1,
            "benchmark fixture must contain exactly one mode declaration"
        );
        if indexed {
            fs::write(&source, template.replacen(marker, "= 1 ==", 1))?;
        } else {
            fs::write(&source, template)?;
        }
        let binary = dir.join(if cfg!(windows) {
            "catalog.exe"
        } else {
            "catalog"
        });
        let s = source.as_os_str();
        let b = binary.as_os_str();
        let o = OsStr::new;
        let mut zig_output = OsString::from("-femit-bin=");
        zig_output.push(b);
        let flags = match self {
            Self::Php | Self::Python | Self::Bun => {
                let bytes = fs::metadata(&source)?.len();
                let mut argv = vec![tool.into()];
                if matches!(self, Self::Php) {
                    argv.push("-n".into());
                }
                argv.push(source.into());
                return Ok(Workload {
                    argv,
                    bytes,
                    kind: ArtifactKind::Script,
                });
            }
            Self::C | Self::Fortran => vec![o("-O3"), s, o("-o"), b],
            Self::Rust => vec![
                o("--edition=2024"),
                o("-C"),
                o("opt-level=3"),
                s,
                o("-o"),
                b,
            ],
            Self::Go => vec![o("build"), o("-o"), b, s],
            Self::Zig => vec![o("build-exe"), o("-O"), o("ReleaseFast"), s, &zig_output],
            Self::Goose => vec![o("build"), s, o("-O2"), o("--offline"), o("-o"), b],
        };
        let command: work::Args = [o(tool)]
            .into_iter()
            .chain(flags)
            .map(OsString::from)
            .collect();
        work::run(dir, &command, BUILD_TIMEOUT, None)?.require("benchmark build")?;
        let bytes = fs::metadata(&binary)?.len();
        Ok(Workload {
            argv: vec![binary.into()],
            bytes,
            kind: ArtifactKind::Executable,
        })
    }
}

#[derive(Serialize)]
struct Row {
    language: &'static str,
    tool_version: String,
    checksum: u64,
    timing: bench::Timing,
    artifact: Artifact,
}

struct Workload {
    argv: work::Args,
    bytes: u64,
    kind: ArtifactKind,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum ArtifactKind {
    Script,
    Executable,
}

#[derive(Serialize)]
struct Artifact {
    kind: ArtifactKind,
    baseline_bytes: u64,
    candidate_bytes: u64,
}

#[derive(Serialize)]
struct Environment {
    cpu: String,
    system: &'static str,
    architecture: &'static str,
}

#[derive(Serialize)]
struct Bundle {
    logical_assets: usize,
    baseline_bytes: u64,
    candidate_bytes: u64,
    bytes_saved: u64,
}

#[derive(Serialize)]
struct Report {
    environment: Environment,
    rows: usize,
    queries: usize,
    domain: usize,
    catalog: Vec<Row>,
    bundle: Bundle,
}

fn reference_checksum() -> u64 {
    // Materialize the reference key/price mapping independently of the timed code.
    let mapping: std::collections::BTreeMap<_, _> = (0..ROWS)
        .map(|i| ((i * 7919 + 17) % DOMAIN, (i * 31 + 11) % 10007))
        .collect();
    assert_eq!(mapping.len(), ROWS);
    (0..QUERIES)
        .map(|j| *mapping.get(&((j * 3571 + 23) % DOMAIN)).unwrap_or(&0) as u64 * (j + 1) as u64)
        .sum()
}

fn catalog(language: Language, root: &Path, options: &Options, checksum: u64) -> Result<Row> {
    let (name, tool, _, _) = language.details();
    let version_arg = if matches!(language, Language::Go | Language::Zig) {
        "version"
    } else {
        "--version"
    };
    let version = work::run(root, &[tool.into(), version_arg.into()], RUN_TIMEOUT, None)?
        .require("tool version")?;
    let tool_version = String::from_utf8(version.stdout)?
        .lines()
        .next()
        .unwrap_or_default()
        .to_owned();
    let before = root.join("baseline");
    let after = root.join("candidate");
    fs::create_dir_all(&before)?;
    fs::create_dir_all(&after)?;
    let baseline = language.workload(&before, false)?;
    let candidate = language.workload(&after, true)?;
    let timing = bench::measure(options.runs.into(), options.warmups.into(), |indexed| {
        let (dir, workload) = if indexed {
            (&after, &candidate)
        } else {
            (&before, &baseline)
        };
        let run = work::run(dir, &workload.argv, RUN_TIMEOUT, None)?.require("catalog workload")?;
        let observed = std::str::from_utf8(&run.stdout)?.trim().parse::<u64>()?;
        ensure!(
            observed == checksum,
            "checksum mismatch in {name}: {observed} != {checksum}"
        );
        Ok(run.seconds)
    })?;
    Ok(Row {
        language: name,
        tool_version,
        checksum,
        timing,
        artifact: Artifact {
            kind: baseline.kind,
            baseline_bytes: baseline.bytes,
            candidate_bytes: candidate.bytes,
        },
    })
}

fn bundle(root: &Path) -> Result<Bundle> {
    const LOGICAL_ASSETS: usize = 9;
    const ASSET_BYTES: usize = 128 * 1024;
    let before = root.join("bundle-baseline");
    let after = root.join("bundle-candidate");
    fs::create_dir_all(&before)?;
    fs::create_dir_all(&after)?;
    let mut manifests = [Vec::new(), Vec::new()];
    for logical in 0..LOGICAL_ASSETS {
        let content: Vec<_> = (0..ASSET_BYTES)
            .map(|i| ((i * 31 + (i >> 8) * 7 + (logical % 5) * 19) & 255) as u8)
            .collect();
        let digest = format!("{:x}", Sha256::digest(&content));
        for (side, prefix) in [&before, &after].into_iter().enumerate() {
            let name = if side == 0 {
                format!("asset-{logical}")
            } else {
                digest.clone()
            };
            let path = prefix.join(&name);
            if !path.exists() {
                fs::write(path, &content)?;
            }
            manifests[side].push(name);
        }
    }
    for (dir, manifest) in [(&before, &manifests[0]), (&after, &manifests[1])] {
        fs::write(dir.join("manifest.json"), serde_json::to_vec(manifest)?)?;
    }
    for (a, b) in manifests[0].iter().zip(&manifests[1]) {
        ensure!(
            fs::read(before.join(a))? == fs::read(after.join(b))?,
            "logical asset output changed"
        );
    }
    let baseline_bytes = size::summarize(root, Path::new("bundle-baseline"), false, false)?.bytes;
    let candidate_bytes = size::summarize(root, Path::new("bundle-candidate"), false, false)?.bytes;
    Ok(Bundle {
        logical_assets: LOGICAL_ASSETS,
        baseline_bytes,
        candidate_bytes,
        bytes_saved: baseline_bytes - candidate_bytes,
    })
}

fn artifact_size(bytes: u64) -> String {
    let digits = bytes.to_string();
    let mut formatted = String::new();
    for (i, digit) in digits.bytes().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            formatted.push(',');
        }
        formatted.push(char::from(digit));
    }
    formatted.push_str(" B");
    formatted
}

fn chart(data: &Report) -> Result<String> {
    let height = 222 + data.catalog.len() * 53;
    let max_ratio = data
        .catalog
        .iter()
        .map(|row| row.timing.speedup)
        .fold(1.0f64, f64::max);
    let mut image = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="940" height="{height}" viewBox="0 0 940 {height}" role="img" aria-labelledby="title desc">
<title id="title">Catalog lookup benchmark</title>
<desc id="desc">Median wall time and artifact size before and after indexing, with a logarithmic speedup bar for each toolchain. Sizes are for compiled executables or scripts.</desc>
<defs><pattern id="paper" width="91" height="56" patternUnits="userSpaceOnUse"><path d="M4 12h3m64 16h4m-43 9h2m51-31h3m-37 24h2m-46 18h4m54-5h3" fill="none" stroke="#694624" stroke-opacity=".21" stroke-width="1"/></pattern><pattern id="ink" width="6" height="6" patternUnits="userSpaceOnUse"><path d="M-2 6l8-8M3 8l5-5" stroke="#efcca0" stroke-width="1" stroke-opacity=".22"/></pattern></defs>
<rect width="940" height="{height}" fill="#eed5a8"/>
<rect width="940" height="{height}" fill="url(#paper)"/>
<rect x="14" y="14" width="912" height="{}" fill="none" stroke="#5f3f26" stroke-width="1.5"/>
<g fill="#2f2116" font-family="Georgia, serif">
<text x="43" y="66" font-size="36" font-weight="bold">The cost of a lookup</text>
<text x="44" y="94" font-size="17">5,000 rows · 7,000 queries · linear scan vs. indexed lookup</text>
</g>
<g font-family="monospace" font-size="13" font-weight="bold" fill="#613c25">
<text x="44" y="140">TOOLCHAIN</text><text x="316" y="140" text-anchor="end">TIME BEFORE</text><text x="430" y="140" text-anchor="end">TIME AFTER</text><text x="548" y="140" text-anchor="end">SIZE BEFORE</text><text x="666" y="140" text-anchor="end">SIZE AFTER</text><text x="713" y="140">SPEEDUP · LOG SCALE</text>
</g>
"##,
        height - 28
    );
    for (i, row) in data.catalog.iter().enumerate() {
        let y = 171 + 53 * i;
        let ratio = row.timing.speedup;
        let width = if max_ratio > 1.0 {
            112.0 * ratio.max(1.0).ln() / max_ratio.ln()
        } else {
            0.0
        };
        writeln!(
            image,
            r##"<path d="M43 {}h853" stroke="#967451" stroke-opacity=".48"/>
<g fill="#302116" font-family="monospace" font-size="16"><text x="44" y="{y}">{}</text><text x="316" y="{y}" text-anchor="end">{:.2} ms</text><text x="430" y="{y}" text-anchor="end">{:.2} ms</text><text x="548" y="{y}" text-anchor="end">{}</text><text x="666" y="{y}" text-anchor="end">{}</text><text x="894" y="{y}" text-anchor="end" font-weight="bold">{ratio:.2}×</text></g>
<rect x="713" y="{}" width="{width:.1}" height="14" fill="#704528"/><rect x="713" y="{}" width="{width:.1}" height="14" fill="url(#ink)"/>"##,
            y + 18,
            row.language,
            row.timing.baseline_seconds * 1000.0,
            row.timing.candidate_seconds * 1000.0,
            artifact_size(row.artifact.baseline_bytes),
            artifact_size(row.artifact.candidate_bytes),
            y - 12,
            y - 12
        )?;
    }
    let saved_percent = 100.0 * data.bundle.bytes_saved as f64 / data.bundle.baseline_bytes as f64;
    writeln!(
        image,
        r##"<text x="44" y="{}" fill="#56341e" font-family="Georgia, serif" font-size="18">Asset bundle · Before {:.1} KiB · After {:.1} KiB · {:.1}% smaller</text></svg>"##,
        height - 30,
        data.bundle.baseline_bytes as f64 / 1024.0,
        data.bundle.candidate_bytes as f64 / 1024.0,
        saved_percent
    )?;
    Ok(image)
}

fn main() -> Result<()> {
    let options = Options::parse();
    let root = tempfile::tempdir()?;
    let selected = if options.only.is_empty() {
        &ALL[..]
    } else {
        &options.only
    };
    let checksum = reference_checksum();
    let mut results = Vec::new();
    for (ix, language) in selected.iter().copied().enumerate() {
        let dir = root.path().join(ix.to_string());
        fs::create_dir_all(&dir)?;
        eprintln!("Benchmarking {}", language.details().0);
        results.push(
            catalog(language, &dir, &options, checksum)
                .with_context(|| format!("{} benchmark", language.details().0))?,
        );
    }
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|source| {
            source.lines().find_map(|line| {
                line.strip_prefix("model name")
                    .and_then(|line| line.split_once(':'))
                    .map(|(_, value)| value.trim().to_owned())
            })
        })
        .unwrap_or_else(|| std::env::consts::ARCH.to_owned());
    let data = Report {
        environment: Environment {
            cpu,
            system: std::env::consts::OS,
            architecture: std::env::consts::ARCH,
        },
        rows: ROWS,
        queries: QUERIES,
        domain: DOMAIN,
        catalog: results,
        bundle: bundle(root.path())?,
    };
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
