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
mod calibration;
mod platform;
mod plugin;
mod providers;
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
    Plugin {
        #[command(subcommand)]
        operation: plugin::Operation,
    },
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
        #[arg(long)]
        verify_plugins: bool,
    },
    /// Print an approval-only calibration draft
    Calibrate {
        #[arg(long)]
        copy: bool,
    },
    Demo,
    #[command(hide = true)]
    Service {
        component: String,
    },
}
#[derive(Args, Default)]
struct Setup {
    #[arg(value_parser=["providers"])]
    scope: Option<String>,
    /// Enable owner-confirmed OS preflight only
    #[arg(long)]
    enable_permit: bool,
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

    if matches!(cli.action, Action::Doctor { .. }) {
        platform::signing_status()
    }
    let upgrade = matches!(cli.action, Action::Upgrade(_));
    if let Action::Setup(s) | Action::Upgrade(s) = &cli.action {
        ensure!(
            !upgrade || s.scope.is_none(),
            "Use setup providers for provider settings"
        );
        if s.enable_permit {
            providers::require_owner()?;
        }
        if cli.dry_run
            && (s.scope.is_some()
                || (s.enable_permit
                    && !upgrade
                    && s.profile.is_none()
                    && providers::csx(&ctx).is_ok()))
        {
            println!(
                "Plan only. Back up and merge provider settings. Owner preflight requested {}",
                s.enable_permit
            );
            return Ok(());
        }
    }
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
    if let Action::Calibrate { copy } = cli.action {
        return calibration::draft(&ctx, &ctx.read()?, copy);
    }
    if let Action::Doctor {
        verify_plugins: true,
        report: false,
    } = cli.action
    {
        return calibration::plugins(&ctx);
    }
    let _lock = ctx.lock()?;
    let mut st = ctx.read()?;
    match cli.action {
        Action::Plugin { operation } => plugin::run(&ctx, operation),
        Action::Setup(s) | Action::Upgrade(s) => {
            ensure!(
                !upgrade || st.profile.is_some(),
                "Run cortexgate setup first"
            );
            let enable = s.enable_permit;
            if s.scope.is_some()
                || (!upgrade
                    && enable
                    && s.profile.is_none()
                    && s.url.is_none()
                    && s.tag.is_none()
                    && providers::csx(&ctx).is_ok())
            {
                ensure!(
                    s.profile.is_none()
                        && s.url.is_none()
                        && s.tag.is_none()
                        && s.team_url.is_none()
                        && s.postgres_file.is_none()
                        && s.device.is_none()
                        && s.sas.is_none()
                        && s.identity.is_none(),
                    "Run the installation and setup providers separately"
                );
                return providers::setup(&ctx, &mut st, enable);
            }
            let mut s = s;
            s.profile = Some(Profile::select(
                s.profile.or(st.profile),
                s.non_interactive,
            )?);
            let mut configure = enable;
            if !configure
                && !s.non_interactive
                && !upgrade
                && s.team_url.is_none()
                && s.profile != Some(Profile::Team)
                && io::stdin().is_terminal()
            {
                eprint!("Back up and merge Codex and AGY settings after installation? [y/N] ");
                let mut answer = String::new();
                io::stdin().read_line(&mut answer)?;
                configure = matches!(answer.trim(), "y" | "Y" | "yes");
            }
            install(&ctx, &mut st, s, upgrade)?;
            if configure {
                providers::setup(&ctx, &mut st, enable).context(
                    "Installation succeeded. Resolve provider settings and retry setup providers",
                )?
            } else {
                println!("Next run cortexgate setup providers");
            }
            Ok(())
        }
        Action::Backup => {
            ensure!(!st.files.is_empty(), "Nothing installed");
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
        Action::Doctor {
            report,
            verify_plugins,
        } => {
            if verify_plugins {
                calibration::plugins(&ctx)?
            }
            doctor(&ctx, &st, report)
        }
        Action::Calibrate { .. } => unreachable!(),
        Action::Demo => demo(&ctx),
        Action::Service { .. } => unreachable!(),
    }
}
fn doctor(ctx: &Home, st: &State, report: bool) -> Result<()> {
    let mut ok = st.profile.is_some() || (!st.files.is_empty() && providers::csx(ctx).is_ok());
    let mut checks = BTreeMap::new();
    for (p, f) in &st.files {
        let valid = ctx.matches(p, f)?;
        ok &= valid;
        if f.kind == "bin" {
            checks.insert(p.file_name().unwrap().to_string_lossy(), valid);
        }
    }
    let permit = if st.files.values().any(|entry| entry.kind == "permit") {
        let verified = providers::permit(ctx, &["verify"]).is_ok();
        ok &= verified;
        if verified {
            "OWNER_CONFIRMATION"
        } else {
            "BLOCKED"
        }
    } else {
        "UNMANAGED"
    };
    // Keep stdout machine-readable for installer and diagnostics clients.
    if st.profile == Some(Profile::Full) {
        ok &= platform::ready();
    }
    let pins = ctx.base.join("local.sha256");
    let local = cfg!(target_os = "macos") && st.profile.is_none() && pins.try_exists()?;
    if local {
        ctx.check(&pins)?;
        let expected = parse_manifest(
            &fs::read_to_string(pins)?,
            concat!("v", env!("CARGO_PKG_VERSION")),
            &release::target(),
        )?;
        let names = [
            "csx",
            "nx",
            "cortexgate",
            "cortex-nexus",
            "atlasd",
            "latticed",
            "cortex-microd",
            "cortex-secret-brokerd",
            "cortex-config",
            "cortex-source-host",
        ];
        ensure!(expected.len() == names.len(), "Incomplete local inventory");
        if st.files.is_empty() {
            ok = true;
        }
        for name in names {
            let mut path = ctx.tool(name);
            if name == "cortex-nexus" && path.is_symlink() {
                ensure!(
                    fs::read_link(&path)? == Path::new("nexus-server"),
                    "Unexpected Nexus alias"
                );
                path = ctx.tool("nexus-server");
            }
            ctx.check(&path)?;
            let valid = path.is_file()
                && expected.get(name) == Some(&digest(&path)?)
                && platform::signed(&path);
            checks.insert(name.into(), valid);
            ok &= valid;
        }
    }
    let summary = serde_json::json!({"ready":ok,"permit":permit,"local_pins":local,"profile":st.profile,"binaries":checks,"os":std::env::consts::OS,"architecture":std::env::consts::ARCH});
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
