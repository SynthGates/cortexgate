use super::*;

#[derive(Subcommand)]
pub enum Operation {
    Install { plugin_id: String },
    Status { plugin_id: String },
    Uninstall { plugin_id: String },
}

pub fn run(ctx: &Home, op: Operation) -> Result<()> {
    let id = match &op {
        Operation::Install { plugin_id }
        | Operation::Status { plugin_id }
        | Operation::Uninstall { plugin_id } => plugin_id,
    };
    ensure!(id == "cortex.secret", "Unsupported plugin");
    #[cfg(target_os = "macos")]
    return manage(ctx, op);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = ctx;
        bail!("Plugin lifecycle requires macOS")
    }
}

#[cfg(target_os = "macos")]
fn manage(ctx: &Home, op: Operation) -> Result<()> {
    use std::os::unix::{
        fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt},
        net::UnixStream,
    };
    let uid = String::from_utf8(Command::new("/usr/bin/id").arg("-u").output()?.stdout)?
        .trim()
        .parse::<u32>()?;
    let domain = format!("gui/{uid}");
    let label = "dev.thanon.cortex-secret-brokerd";
    let target = format!("{domain}/{label}");
    let plist = ctx.home.join(format!("Library/LaunchAgents/{label}.plist"));
    let base = ctx.home.join(".cortex-secret/console");
    let root = base.join("projects");
    let socket = base.join("broker.sock");
    let issuer = base.join("issuer.json");
    let broker = base.join("broker.json");
    for path in [&plist, &issuer, &broker, &root.join("DEVS/.console.lock")] {
        ctx.check(path)?;
    }
    let launch = |args: &[&str]| -> Result<bool> {
        Ok(Command::new("/bin/launchctl")
            .args(args)
            .output()?
            .status
            .success())
    };
    let loaded = || launch(&["print", &target]);
    let healthy = || {
        socket
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_socket() && m.uid() == uid && m.mode() & 0o777 == 0o600)
            && UnixStream::connect(&socket).is_ok()
    };
    if matches!(op, Operation::Status { .. }) {
        let live = loaded()? && healthy();
        println!(
            "cortex.secret {}",
            if live {
                "healthy"
            } else if plist.exists() {
                "offline"
            } else {
                "not installed"
            }
        );
        ensure!(live, "Broker unavailable");
        return Ok(());
    }
    if loaded()? {
        if matches!(op, Operation::Install { .. }) && healthy() {
            return Ok(());
        }
        ensure!(launch(&["bootout", &target])?, "Cannot stop broker");
        for _ in 0..50 {
            if !loaded()? && !healthy() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        ensure!(!loaded()? && !healthy(), "Broker still running");
    }
    if matches!(op, Operation::Uninstall { .. }) {
        if plist.exists() {
            fs::remove_file(plist)?;
        }
        println!("Service removed. Vault and identities retained.");
        return Ok(());
    }
    for dir in [&base, &root, &root.join("DEVS")] {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
        let m = dir.metadata()?;
        ensure!(
            m.uid() == uid && m.mode() & 0o077 == 0,
            "Private directories required"
        );
    }
    if let Ok(m) = socket.symlink_metadata() {
        ensure!(
            m.file_type().is_socket()
                && m.uid() == uid
                && UnixStream::connect(&socket)
                    .is_err_and(|e| e.kind() == io::ErrorKind::ConnectionRefused),
            "Unexpected socket"
        );
        fs::remove_file(&socket)?;
    }
    let bin = ctx.tool("cortex-secret-brokerd");
    let cli = ctx.tool("csx");
    for path in [&bin, &cli] {
        ctx.check(path)?;
        ensure!(path.is_file(), "Install signed Cortex binaries first");
    }
    let seed = base.join(".cortex-secret/issuer.seed");
    ctx.check(&seed)?;
    if !seed.exists() {
        ensure!(!issuer.exists(), "Restore missing issuer");
        let out = Command::new(cli)
            .env("HOME", &base)
            .args(["secret", "issuer", "init"])
            .output()?;
        ensure!(out.status.success(), "Issuer initialization failed");
        fs::set_permissions(&seed, fs::Permissions::from_mode(0o400))?;
        atomic(&issuer, &out.stdout, false)?;
    }
    ensure!(
        issuer.is_file() && seed.metadata()?.mode() & 0o777 == 0o400,
        "Check issuer key and public metadata"
    );
    let out = Command::new(&bin).arg("public").output()?;
    ensure!(out.status.success(), "Broker identity unavailable");
    if broker.exists() {
        ensure!(fs::read(&broker)? == out.stdout, "Broker identity changed");
    } else {
        atomic(&broker, &out.stdout, false)?;
    }
    let xml = |path: &Path| {
        path.to_string_lossy()
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    let data = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict><key>Label</key><string>{label}</string>
<key>ProgramArguments</key><array><string>{}</string><string>--console</string><string>{}</string><string>{}</string><string>{}</string></array>
<key>RunAtLoad</key><true/></dict></plist>"#,
        xml(&bin),
        xml(&socket),
        xml(&root),
        xml(&issuer)
    );
    atomic(&plist, data.as_bytes(), false)?;
    ensure!(
        launch(&[
            "bootstrap",
            &domain,
            plist.to_str().context("Invalid path")?
        ])?,
        "LaunchAgent bootstrap failed"
    );
    for _ in 0..100 {
        if healthy() {
            println!("cortex.secret healthy");
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    bail!("Broker did not start")
}
