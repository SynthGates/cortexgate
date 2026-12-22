//! Local lifecycle manager for verified CortexGate releases.
use anyhow::{Context, Result, bail, ensure};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
mod platform;
mod release;
mod state;
use release::*;
use state::*;

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    action: Action,
    #[arg(long, global = true)]
    dry_run: bool,
}
#[derive(Subcommand)]
enum Action {
    /// Install a signed distribution
    Setup(Setup),
    /// Replace an existing installation after checking every artifact
    Upgrade(Setup),
    Uninstall {
        #[arg(long)]
        restore_providers: bool,
    },
    Backup,
    Restore {
        snapshot: String,
    },
    Status {
        #[arg(long)]
        network: bool,
    },
    Doctor {
        #[arg(long)]
        report: bool,
    },
    Demo,
    #[command(hide = true)]
    Service {
        component: String,
    },
}
#[derive(Args, Default)]
struct Setup {
    #[arg(long, value_enum)]
    profile: Option<Profile>,
    #[arg(long)]
    url: Option<String>,
    #[arg(long)]
    tag: Option<String>,
    #[arg(long)]
    non_interactive: bool,
    /// Use a private file containing a PostgreSQL connection URL instead of Docker
    #[arg(long)]
    postgres_file: Option<PathBuf>,
    #[arg(long)]
    team_url: Option<String>,
    #[arg(long)]
    device: Option<PathBuf>,
    #[arg(long)]
    sas: Option<String>,
    /// Existing macOS signing certificate SHA-1 fingerprint
    #[arg(long)]
    identity: Option<String>,
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, ValueEnum, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
enum Profile {
    Cli,
    Full,
    Team,
}
impl Profile {
    fn select(opt: Option<Self>, batch: bool) -> Result<Self> {
        if let Some(p) = opt {
            return Ok(p);
        }
        if batch || !io::stdin().is_terminal() {
            return Ok(Self::Cli);
        }
        eprint!("1 CLI only (default)   2 Full local   3 Team client\nSelect profile > ");
        let mut s = String::new();
        io::stdin().read_line(&mut s)?;
        match s.trim() {
            "" | "1" | "cli" => Ok(Self::Cli),
            "2" | "full" => Ok(Self::Full),
            "3" | "team" => Ok(Self::Team),
            _ => bail!("Choose cli, full or team"),
        }
    }
}
fn main() {
    if let Err(e) = run() {
        eprintln!("CortexGate: {e:#}");
        std::process::exit(1)
    }
}
fn run() -> Result<()> {
    let cli = Cli::parse();
    let ctx = Home::open()?;
    if let Action::Service { component } = &cli.action {
        return platform::service(&ctx, component);
    }

    let upgrade = matches!(cli.action, Action::Upgrade(_));
    if cli.dry_run {
        let st = ctx.read()?;
        println!("Plan only. Destination {}", ctx.bin.display());
        match &cli.action {
            Action::Setup(s) | Action::Upgrade(s) => println!(
                "{:?} · verify Ed25519 and SHA-256, back up, swap, health check",
                s.profile.or(st.profile).unwrap_or(Profile::Cli)
            ),
            _ => println!("No files or services changed"),
        }
        return Ok(());
    }
    let _lock = ctx.lock()?;
    let mut st = ctx.read()?;
    match cli.action {
        Action::Setup(s) | Action::Upgrade(s) => {
            ensure!(
                !upgrade || st.profile.is_some(),
                "Run cortexgate setup first"
            );
            install(&ctx, &mut st, s, upgrade)
        }
        Action::Backup => {
            ensure!(st.profile.is_some(), "Nothing installed");
            println!(
                "Snapshot {}",
                ctx.snapshot(st.files.keys())?
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
            );
            Ok(())
        }
        Action::Restore { snapshot } => ctx.restore(&snapshot),
        Action::Uninstall { restore_providers } => ctx.uninstall(&st, restore_providers),
        Action::Status { network } => {
            println!("Profile {:?} release {}", st.profile, st.tag);
            if network {
                platform::endpoints(&ctx, &st)
            }
            Ok(())
        }
        Action::Doctor { report } => doctor(&ctx, &st, report),
        Action::Demo => demo(&ctx),
        Action::Service { .. } => unreachable!(),
    }
}
fn doctor(ctx: &Home, st: &State, report: bool) -> Result<()> {
    let mut ok = st.profile.is_some();
    let mut checks = BTreeMap::new();
    for (p, f) in &st.files {
        let valid = ctx.matches(p, f)?;
        ok &= valid;
        if f.kind == "bin" {
            checks.insert(p.file_name().unwrap().to_string_lossy(), valid);
        }
    }
    if st.profile == Some(Profile::Full) {
        ok &= platform::ready();
    }
    let summary = serde_json::json!({"ready":ok,"profile":st.profile,"binaries":checks,"os":std::env::consts::OS,"architecture":std::env::consts::ARCH});
    if report {
        atomic(
            &ctx.base.join("diagnostics.json"),
            summary.to_string().as_bytes(),
            false,
        )?;
        println!("Redacted report in ~/.config/cortex/gate/diagnostics.json");
    }
    println!("{summary}");
    ensure!(
        ok,
        "Verify local customizations, then run cortexgate setup to repair missing tools"
    );
    Ok(())
}
fn demo(ctx: &Home) -> Result<()> {
    let dir = tempfile::tempdir()?;
    fs::create_dir(dir.path().join(".lattice"))?;
    fs::write(dir.path().join("sample.rs"), "pub fn price() -> u8 { 4 }\n")?;
    let cmd = || {
        let mut c = Command::new(ctx.tool("csx"));
        c.current_dir(dir.path())
            .env("CSX_PERMIT_DENY", "1")
            .env("HOME", dir.path());
        c
    };
    ensure!(
        cmd()
            .args(["focus", "price", "sample.rs"])
            .status()?
            .success(),
        "Demo focus failed"
    );
    let mut edit = cmd()
        .args(["batch", "--verify-cmd", "git --version"])
        .stdin(Stdio::piped())
        .spawn()?;
    edit.stdin
        .take()
        .unwrap()
        .write_all(b"SUB sample.rs '4' '5'\n")?;
    ensure!(
        edit.wait()?.success()
            && fs::read_to_string(dir.path().join("sample.rs"))?.contains("{ 5 }"),
        "Demo edit failed"
    );
    println!("Verified a two-call edit in an isolated project.");
    Ok(())
}
