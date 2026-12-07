use clap::{Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    error::Error,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{Command, ExitCode, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Parser)]
#[command(name = "rulebook", version, about)]
struct Cli {
    #[command(subcommand)]
    command: SubcommandArgs,
}

#[derive(Subcommand)]
enum SubcommandArgs {
    /// Run YAML scenarios against compiled Rulebook modules in a local Soroban test environment.
    Simulate {
        /// Scenario files, evaluated in the specified order.
        #[arg(required = true)]
        scenarios: Vec<PathBuf>,
        /// Directory containing the Rulebook module Wasm files.
        #[arg(long, env = "RULEBOOK_WASM_DIR")]
        wasm_dir: PathBuf,
        /// Path to rulebook-host from the matching rulebook-modules release.
        #[arg(long, env = "RULEBOOK_HOST", default_value = "rulebook-host")]
        host: PathBuf,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Format {
    #[value(alias = "md")]
    Markdown,
    Json,
}

#[derive(Serialize, Deserialize)]
struct Report {
    schema: u8,
    name: String,
    passed: bool,
    steps: Vec<Step>,
    balances: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize)]
struct Step {
    number: usize,
    operation: String,
    expected: String,
    actual: String,
    matched: bool,
    error_code: Option<u32>,
}

fn simulate(path: &Path, host: &Path, wasm_dir: &Path) -> Result<Report> {
    let source = std::fs::read(path)?;
    let yaml: serde_yaml::Value = serde_yaml::from_slice(&source)?;
    let input = serde_json::to_vec(&yaml)?;
    let mut child = Command::new(host)
        .arg(wasm_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("could not start {}: {error}", host.display()))?;
    let input_result = child
        .stdin
        .take()
        .ok_or("host stdin unavailable")?
        .write_all(&input);
    let output = child.wait_with_output()?;
    if !output.status.success() {
        return Err(format!(
            "host failed ({}): {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    input_result?;
    let report: Report = serde_json::from_slice(&output.stdout)?;
    if report.schema != 1 {
        return Err(format!("unsupported host report schema {}", report.schema).into());
    }
    Ok(report)
}

fn markdown_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\\', "\\\\")
        .replace('|', "\\|")
        .replace(['\r', '\n'], " ")
}

fn write_markdown(mut out: impl Write, reports: &[Report]) -> io::Result<()> {
    for report in reports {
        writeln!(out, "## {}\n", markdown_text(&report.name))?;
        writeln!(
            out,
            "**{}**\n",
            if report.passed {
                "All expectations matched"
            } else {
                "Expectations differed"
            }
        )?;
        writeln!(
            out,
            "| Step | Operation | Expected | Observed | Error code | Match |"
        )?;
        writeln!(out, "| --- | --- | --- | --- | --- | --- |")?;
        for step in &report.steps {
            let code = step
                .error_code
                .map_or_else(|| "—".to_owned(), |code| code.to_string());
            writeln!(
                out,
                "| {} | {} | {} | {} | {} | {} |",
                step.number,
                markdown_text(&step.operation),
                markdown_text(&step.expected),
                markdown_text(&step.actual),
                code,
                if step.matched { "yes" } else { "no" }
            )?;
        }
        writeln!(
            out,
            "\n### Final balances in base units\n\n| Investor | Balance |\n| --- | --- |"
        )?;
        for (investor, balance) in &report.balances {
            writeln!(
                out,
                "| {} | {} |",
                markdown_text(investor),
                markdown_text(balance)
            )?;
        }
        writeln!(out)?;
    }
    Ok(())
}

fn run(cli: Cli) -> Result<ExitCode> {
    let SubcommandArgs::Simulate {
        scenarios,
        wasm_dir,
        host,
        format,
    } = cli.command;
    let reports = scenarios
        .iter()
        .map(|path| {
            simulate(path, &host, &wasm_dir).map_err(|error| format!("{}: {error}", path.display()))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut out = io::stdout().lock();
    match format {
        Format::Markdown => write_markdown(&mut out, &reports)?,
        Format::Json => {
            serde_json::to_writer_pretty(&mut out, &reports)?;
            writeln!(out)?;
        }
    }
    Ok(if reports.iter().all(|report| report.passed) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(error) => {
            eprintln!("rulebook: {error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_outcomes_and_escapes_markdown_cells() {
        let report: Report = serde_json::from_str(r#"{"schema":1,"name":"Fund <example>","passed":false,"steps":[{"number":1,"operation":"mint 1 to alpha|beta","expected":"ok","actual":"country-filter","matched":false,"error_code":386}],"balances":{"alpha|beta":"0"}}"#).unwrap();
        let mut text = Vec::new();
        write_markdown(&mut text, &[report]).unwrap();
        let text = String::from_utf8(text).unwrap();
        assert!(text.contains("Fund &lt;example&gt;"));
        assert!(text.contains(r"| 1 | mint 1 to alpha\|beta | ok | country-filter | 386 | no |"));
        assert!(text.contains(r"| alpha\|beta | 0 |"));
    }
}
