use anyhow::{Result, ensure};
use clap::{Args, Parser, Subcommand, ValueEnum};
use optimize_anything::{audit, profile, size, verify, work};
use regex::Regex;
use serde::Serialize;
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[arg(long, global = true, default_value = ".")]
    repo: PathBuf,
    #[command(subcommand)]
    command: Task,
}

#[derive(Subcommand)]
enum Task {
    /// Find unreferenced Rust and Python functions in tracked source
    Audit,
    /// Summarize file sizes and find duplicate content
    Size {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long)]
        tracked: bool,
    },
    /// Profile a Python or Node.js workload
    Profile {
        #[arg(long, value_enum)]
        runtime: profile::Runtime,
        #[arg(long)]
        executable: Option<OsString>,
        #[arg(long, default_value_t = 20)]
        top: usize,
        #[arg(long, default_value_t = 300.0, value_parser = timeout)]
        timeout: f64,
        #[arg(last = true, required = true, num_args = 1..)]
        workload: Vec<OsString>,
    },
    /// Replay newline-delimited JSON inputs against a command
    Replay {
        #[arg(long, value_parser = parse_command)]
        run: work::Args,
        #[arg(long)]
        cases: PathBuf,
        #[arg(long, default_value_t = 30.0, value_parser = timeout)]
        timeout: f64,
    },
    /// Verify and benchmark a proposed commit against a baseline
    Gate {
        baseline: String,
        candidate: String,
        #[command(flatten)]
        checks: CheckArgs,
        #[arg(long, action = clap::ArgAction::Append)]
        compare: Vec<String>,
        #[arg(long, value_parser = parse_command)]
        run: Option<work::Args>,
        #[arg(long, value_enum, default_value = "bytes")]
        output_mode: verify::OutputMode,
        #[arg(long)]
        size: Option<PathBuf>,
        #[arg(long, requires = "run")]
        min_speedup: Option<f64>,
        #[arg(long, requires = "size")]
        min_bytes: Option<u64>,
        #[arg(long, default_value_t = 9)]
        runs: usize,
        #[arg(long, default_value_t = 2)]
        warmup: usize,
        #[arg(long, value_enum, default_value = "json")]
        format: ReportFormat,
    },
    /// Export a test-checked patch for unused private functions
    Prune {
        #[arg(long, default_value = "HEAD")]
        base: String,
        #[arg(long = "id")]
        ids: Vec<String>,
        #[arg(long, default_value_t = 30)]
        limit: usize,
        #[arg(long, default_value_t = 12)]
        batch_size: usize,
        #[arg(long)]
        patch: PathBuf,
        #[command(flatten)]
        checks: CheckArgs,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum ReportFormat {
    Json,
    Markdown,
}

#[derive(Args)]
struct CheckArgs {
    #[arg(long, value_parser = parse_command)]
    prepare: Option<work::Args>,
    #[arg(long, value_parser = parse_command)]
    check: work::Args,
    #[arg(long, value_parser = count_regex)]
    check_count: Option<Regex>,
    #[arg(long, default_value_t = 300.0, value_parser = timeout)]
    timeout: f64,
}

impl From<CheckArgs> for verify::Checks {
    fn from(args: CheckArgs) -> Self {
        Self {
            prepare: args.prepare,
            command: args.check,
            count: args.check_count,
            timeout: Duration::from_secs_f64(args.timeout),
        }
    }
}

fn parse_command(value: &str) -> std::result::Result<work::Args, String> {
    work::args(value).map_err(|err| err.to_string())
}

fn count_regex(value: &str) -> std::result::Result<Regex, String> {
    let pattern = Regex::new(value).map_err(|error| error.to_string())?;
    if pattern.captures_len() < 2 {
        return Err("expected capture group 1 for the test count".into());
    }
    Ok(pattern)
}

fn timeout(value: &str) -> std::result::Result<f64, String> {
    let seconds = value.parse::<f64>().map_err(|error| error.to_string())?;
    if !(0.01..=86_400.0).contains(&seconds) {
        return Err("timeout must be between 0.01 and 86400 seconds".into());
    }
    Ok(seconds)
}

fn output(value: impl Serialize) -> Result<()> {
    let mut out = io::stdout().lock();
    serde_json::to_writer_pretty(&mut out, &value)?;
    writeln!(out)?;
    Ok(())
}

fn execute(cli: Cli) -> Result<u8> {
    let root = work::root(&cli.repo)?;
    match cli.command {
        Task::Audit => output(audit::scan(&root)?)?,
        Task::Size { path, tracked } => output(size::summarize(&root, &path, tracked, true)?)?,
        Task::Profile {
            runtime,
            executable,
            top,
            timeout,
            workload,
        } => {
            ensure!(
                (1..=10000).contains(&top),
                "--top needs to be between 1 and 10000"
            );
            output(profile::collect(
                &root,
                runtime,
                executable,
                workload,
                Duration::from_secs_f64(timeout),
                top,
            )?)?;
        }
        Task::Replay {
            run,
            cases,
            timeout,
        } => output(verify::replay(
            &root,
            &run,
            &cases,
            Duration::from_secs_f64(timeout),
        )?)?,
        Task::Prune {
            base,
            ids,
            limit,
            batch_size,
            patch,
            checks,
        } => {
            ensure!(
                (1..=10000).contains(&limit) && (1..=1000).contains(&batch_size),
                "limit or batch size is outside its supported range"
            );
            let base = work::revision(&root, &base)?;
            output(verify::prune(
                &root,
                &base,
                &checks.into(),
                &ids,
                limit,
                batch_size,
                &patch,
            )?)?;
        }
        Task::Gate {
            baseline,
            candidate,
            checks,
            compare,
            run,
            output_mode,
            size,
            min_speedup,
            min_bytes,
            runs,
            warmup,
            format,
        } => {
            ensure!(
                (3..=1000).contains(&runs) && warmup <= 100,
                "expected 3 to 1000 timed pairs and up to 100 warmups"
            );
            ensure!(
                min_speedup.is_none_or(|n| (0.0..=100.0).contains(&n)),
                "--min-speedup must be between 0 and 100"
            );
            let before = work::revision(&root, &baseline)?;
            let after = work::revision(&root, &candidate)?;
            let compare = compare
                .iter()
                .map(|cmd| work::args(cmd))
                .collect::<Result<_>>()?;
            let result = verify::gate(
                &root,
                &before,
                &after,
                &verify::GateOptions {
                    checks: checks.into(),
                    compare,
                    workload: run,
                    output_mode,
                    size,
                    min_speedup,
                    min_bytes,
                    runs,
                    warmups: warmup,
                },
            )?;
            let accepted = result.accepted;
            match format {
                ReportFormat::Json => output(result)?,
                ReportFormat::Markdown => io::stdout()
                    .lock()
                    .write_all(result.markdown().as_bytes())?,
            }
            return Ok(u8::from(!accepted));
        }
    }
    Ok(0)
}

fn main() -> ExitCode {
    match execute(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("optimize-anything: {error:#}");
            ExitCode::from(2)
        }
    }
}
