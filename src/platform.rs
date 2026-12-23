use super::*;
use rand::{RngCore, rngs::OsRng};
use std::{net::TcpStream, time::Duration};
const SERVICES: [(&str, u16); 3] = [
    ("atlasd", 17340),
    ("cortex-microd", 18765),
    ("nexus-server", 18090),
];

const SIGN_HELP: &str = "No valid local Code Signing identity. Local signing unavailable. Open with: open -a 'Keychain Access' · Certificate Assistant > Create a Certificate > Code Signing. Review trust manually, then run security find-identity -v -p codesigning.";
pub fn signing_status() {
    if cfg!(target_os = "macos") {
        match identity(None) {
            Ok(Some(_)) => println!(
                "Local Codesign identity available. This does not certify installed binaries."
            ),
            Ok(None) => (),
            Err(e) => eprintln!("Local Codesign check: {e}"),
        }
    }
}
pub fn identity(requested: Option<&String>) -> Result<Option<String>> {
    if !cfg!(target_os = "macos") {
        ensure!(requested.is_none(), "Codesign requires macOS");
        return Ok(None);
    }
    let output = Command::new("/usr/bin/security")
        .args(["find-identity", "-v", "-p", "codesigning"])
        .output()?;
    ensure!(
        output.status.success(),
        "Unlock the login Keychain before installing"
    );
    let ids: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|l| l.split_whitespace().nth(1))
        .filter(|v| v.len() == 40 && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from)
        .collect();
    if let Some(id) = requested {
        ensure!(
            ids.contains(id),
            "Signing identity unavailable. Unlock Keychain or select a valid certificate"
        );
        println!("Using selected Code Signing identity");
        return Ok(Some(id.clone()));
    }
    match ids.as_slice() {
        [id] => Ok(Some(id.clone())),
        [] => {
            eprintln!("{SIGN_HELP}");
            Ok(None)
        }
        _ => {
            bail!("Several signing identities available. Choose --identity CERTIFICATE_FINGERPRINT")
        }
    }
}
pub fn sign(path: &Path, id: &str) -> Result<()> {
    for args in [
        &["--force", "--timestamp=none", "--sign", id][..],
        &["--verify", "--strict"][..],
    ] {
        ensure!(
            Command::new("/usr/bin/codesign")
                .args(args)
                .arg(path)
                .status()?
                .success(),
            "Codesign failed before swap"
        );
    }
    Ok(())
}
fn random() -> String {
    let mut bytes = [0u8; 32];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn label(name: &str) -> String {
    format!("dev.synthgates.cortexgate.{name}")
}
fn unit(ctx: &Home, name: &str) -> PathBuf {
    if cfg!(target_os = "macos") {
        ctx.home
            .join("Library/LaunchAgents")
            .join(format!("{}.plist", label(name)))
    } else {
        ctx.home
            .join(".config/systemd/user")
            .join(format!("{}.service", label(name)))
    }
}
fn definition(ctx: &Home, name: &str) -> Result<String> {
    let s = ctx
        .tool("cortexgate")
        .to_str()
        .context("Unsupported home path")?
        .to_owned();
    ensure!(
        !s.chars().any(char::is_control),
        "Control character in path"
    );
    let id = label(name);
    if cfg!(target_os = "macos") {
        let exe = s
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        let home = ctx
            .home
            .to_str()
            .context("Unsupported home")?
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        Ok(format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>Label</key><string>{id}</string>
<key>ProgramArguments</key><array><string>{exe}</string><string>service</string><string>{name}</string></array>
<key>EnvironmentVariables</key><dict><key>HOME</key><string>{home}</string></dict>
<key>RunAtLoad</key><true/><key>KeepAlive</key><true/><key>ThrottleInterval</key><integer>10</integer>
</dict></plist>"#
        ))
    } else {
        Ok(format!(
            "[Unit]\nDescription=CortexGate {name}\n[Service]\nExecStart=%h/.local/bin/cortexgate service {name}\nRestart=on-failure\nUMask=0077\n[Install]\nWantedBy=default.target\n"
        ))
    }
}
pub fn plan(ctx: &Home, s: &Setup, w: &mut WriteSet) -> Result<()> {
    ensure!(
        cfg!(target_os = "macos") || cfg!(target_os = "linux"),
        "Full services require launchd or systemd"
    );
    if !ctx.base.join("postgres").exists() {
        ensure!(
            !ctx.home
                .join(".local/share/cortex/microd.sock")
                .try_exists()?,
            "An existing microd socket is in use. Keep the active service and use CLI mode"
        );
        for (n, port) in SERVICES {
            ensure!(
                !unit(ctx, n).exists()
                    && std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).is_ok(),
                "Existing service or port conflict for {n}. Stop it or use CLI mode"
            );
        }
    }
    for (n, _) in SERVICES {
        w.add(unit(ctx, n), definition(ctx, n)?.into_bytes(), "unit");
    }
    let db = ctx.base.join("postgres");
    if let Some(file) = &s.postgres_file {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            ensure!(
                file.metadata()?.permissions().mode() & 0o077 == 0,
                "Protect the connection file with owner-only permissions"
            );
        }
        let data = fs::read_to_string(file)?;
        let url = data.trim();
        ensure!(
            (url.starts_with("postgres://") || url.starts_with("postgresql://"))
                && !url.chars().any(char::is_whitespace),
            "Expected a single PostgreSQL URL"
        );
        w.add(db, url.as_bytes().to_vec(), "private");
    } else if !db.exists() {
        let pw = random();
        w.add(
            db,
            format!("postgres://cortex:{pw}@127.0.0.1:15432/cortexgate").into_bytes(),
            "private",
        );
        w.add(
            ctx.base.join("db.env"),
            format!("POSTGRES_PASSWORD={pw}\nPOSTGRES_USER=cortex\nPOSTGRES_DB=cortexgate\n")
                .into_bytes(),
            "private",
        );
        w.add(ctx.base.join("compose.yaml"),b"services:\n  db:\n    image: pgvector/pgvector:pg17\n    env_file: db.env\n    restart: unless-stopped\n    ports: ['127.0.0.1:15432:5432']\n    volumes: ['postgres:/var/lib/postgresql/data']\n    healthcheck:\n      test: ['CMD','pg_isready','-U','cortex','-d','cortexgate']\n      interval: 2s\n      timeout: 3s\n      retries: 30\nvolumes:\n  postgres: {}\n".to_vec(),"compose");
    }
    for n in ["local-auth", "atlas-auth"] {
        let p = ctx.base.join(n);
        if !p.exists() {
            w.add(p, random().into_bytes(), "private");
        }
    }
    Ok(())
}
fn registration(ctx: &Home, start: bool) -> Result<()> {
    if cfg!(target_os = "macos") {
        let uid = Command::new("/usr/bin/id").arg("-u").output()?;
        let domain = format!("gui/{}", std::str::from_utf8(&uid.stdout)?.trim());
        for (n, _) in SERVICES {
            let id = format!("{domain}/{}", label(n));
            let ctl = |action: &str| Command::new("/bin/launchctl").args([action, &id]).output();
            if ctl("print")?.status.success() {
                ensure!(
                    ctl("bootout")?.status.success(),
                    "Stop {id} in launchctl before retrying"
                );
            }
            if start {
                ensure!(
                    Command::new("/bin/launchctl")
                        .args(["bootstrap", &domain])
                        .arg(unit(ctx, n))
                        .status()?
                        .success(),
                    "Could not load {id}"
                );
            }
        }
    } else {
        ensure!(
            Command::new("systemctl")
                .args(["--user", "daemon-reload"])
                .status()?
                .success(),
            "Check systemd user session"
        );
        for (n, _) in SERVICES {
            let u = format!("{}.service", label(n));
            let op = if start { "enable" } else { "disable" };
            ensure!(
                Command::new("systemctl")
                    .args(["--user", op, "--now", &u])
                    .status()?
                    .success(),
                "Failed to {op} {u}"
            );
            if start {
                ensure!(
                    Command::new("systemctl")
                        .args(["--user", "restart", &u])
                        .status()?
                        .success(),
                    "Cannot restart {u}"
                );
            }
        }
    }
    Ok(())
}
fn compose(ctx: &Home, start: bool) -> Result<()> {
    // Scope Compose resources to the installation. A reinstall must never
    // adopt a retained database volume with different credentials.
    let digest = digest(&ctx.base.join("db.env"))?;
    let project = format!("cortexgate-local-{}", &digest[..16]);
    let mut c = Command::new("docker");
    c.current_dir(&ctx.base)
        .args(["compose", "-p", &project, "-f", "compose.yaml"]);
    if start {
        c.args(["up", "-d", "--wait"]);
    } else {
        c.arg("down");
    }
    ensure!(
        c.status()?.success(),
        "Check Docker Compose, port 15432 and database health"
    );
    Ok(())
}
pub fn provision(ctx: &Home, st: &mut State, s: &Setup) -> Result<()> {
    ensure!(
        Command::new(ctx.tool("cortex-microd"))
            .arg("--prepare")
            .status()?
            .success(),
        "Verify model downloads and free space"
    );
    st.docker = s.postgres_file.is_none() && ctx.base.join("compose.yaml").exists();
    if st.docker
        && let Err(err) = compose(ctx, true)
    {
        compose(ctx, false)
            .context("Compose failed. Check the local database service before retrying")?;
        return Err(err);
    }
    let result = (|| -> Result<()> {
        let auth = ctx.base.join("local-auth");
        let init = Command::new(ctx.tool("nexus-server"))
            .args(["--init-owner", "--token-stdin", "--project", "LOCAL"])
            .env_clear()
            .env("HOME", &ctx.home)
            .env("NEXUS_ENV", "production")
            .env(
                "NEXUS_DATABASE_URL",
                fs::read_to_string(ctx.base.join("postgres"))?,
            )
            .stdin(fs::File::open(&auth)?)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()?;
        ensure!(
            init.success(),
            "Cannot initialize PostgreSQL. Check connection, pgvector and migration permissions"
        );
        registration(ctx, true)?;
        for _ in 0..60 {
            if ready() {
                println!(
                    "SSR http://127.0.0.1:18090 · broker installed, pairing required before activation"
                );
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(500));
        }
        bail!("Service startup failed. Check the PostgreSQL URL and loopback ports")
    })();
    if result.is_err() {
        stop(ctx, st)?;
    }
    result
}
pub fn ready() -> bool {
    SERVICES.iter().all(|(_, p)| {
        TcpStream::connect_timeout(&([127, 0, 0, 1], *p).into(), Duration::from_millis(200)).is_ok()
    }) && Command::new("/usr/bin/curl")
        .args([
            "-q",
            "--noproxy",
            "*",
            "-fsS",
            "--max-time",
            "2",
            "http://127.0.0.1:18090/api/readyz",
        ])
        .output()
        .is_ok_and(|o| {
            o.status.success()
                && serde_json::from_slice::<serde_json::Value>(&o.stdout)
                    .is_ok_and(|v| v["status"] == "ready")
        })
}
pub fn stop(ctx: &Home, st: &State) -> Result<()> {
    registration(ctx, false)?;
    if st.docker {
        compose(ctx, false)?;
    }
    Ok(())
}
pub fn recover(ctx: &Home, st: &State) -> Result<()> {
    if st.profile == Some(Profile::Full) {
        if st.docker {
            compose(ctx, true)?;
        }
        registration(ctx, true)?;
    }
    Ok(())
}
pub fn service(ctx: &Home, name: &str) -> Result<()> {
    let (_, port) = SERVICES
        .iter()
        .find(|(n, _)| *n == name)
        .context("Unknown service")?;
    let mut c = Command::new(ctx.tool(name));
    c.current_dir(&ctx.base)
        .env_clear()
        .env("HOME", &ctx.home)
        .env("PATH", "/usr/bin:/bin");
    let addr = format!("127.0.0.1:{port}");
    match name {
        "atlasd" => {
            c.env("ATLASD_LISTEN", addr)
                .env("ATLASD_DATA_DIR", ctx.base.join("repos"))
                .env(
                    "ATLASD_AUTH_TOKEN",
                    fs::read_to_string(ctx.base.join("atlas-auth"))?,
                )
                .env("ATLASD_REQUIRE_READ_AUTH", "1");
        }
        "nexus-server" => {
            c.env("NEXUS_LISTEN_ADDR", addr)
                .env("NEXUS_ENV", "production")
                .env(
                    "NEXUS_DATABASE_URL",
                    fs::read_to_string(ctx.base.join("postgres"))?,
                );
        }
        "cortex-microd" => {
            let cwd = ctx.home.join(".local/share/cortex");
            fs::create_dir_all(&cwd)?;
            c.current_dir(cwd)
                .args(["--port", &port.to_string(), "--uds-path", "./microd.sock"]);
        }
        _ => unreachable!(),
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        Err(c.exec().into())
    }
    #[cfg(not(unix))]
    {
        ensure!(c.status()?.success(), "Service failed");
        Ok(())
    }
}
pub fn team_plan(ctx: &Home, s: &Setup) -> Result<()> {
    let u = s
        .team_url
        .as_deref()
        .context("Provide --team-url, --device and verified --sas")?;
    ensure!(
        u.starts_with("https://")
            && !u.contains(['@', '#', '?'])
            && s.device.as_ref().is_some_and(|p| p.is_file())
            && s.sas.as_ref().is_some_and(|s| !s.is_empty()),
        "Check HTTPS endpoint and pairing parameters"
    );
    ensure!(
        !ctx.home.join(".config/cortex/nexus.json").is_symlink(),
        "Invalid login path"
    );
    Ok(())
}
pub fn team(ctx: &Home, st: &mut State, s: &Setup, dir: &Path, paths: &[PathBuf]) -> Result<()> {
    let url = s.team_url.as_ref().unwrap();
    let file = ctx.home.join(".config/cortex/nexus.json");
    let prior = file
        .exists()
        .then(|| dir.join(paths.binary_search(&file).unwrap().to_string()));
    ensure!(
        !io::stdin().is_terminal(),
        "Provide the Nexus token via private stdin"
    );
    ensure!(
        Command::new(ctx.tool("nx"))
            .env_remove("CORTEX_NEXUS_CONFIG")
            .args(["auth", "login", "--url", url, "--token-stdin"])
            .status()?
            .success(),
        "Login failed. Check team URL and token"
    );
    st.files.insert(
        file.clone(),
        Entry {
            hash: digest(&file)?,
            kind: "provider".into(),
            prior,
            executable: false,
        },
    );
    st.team = url.clone();
    ensure!(
        Command::new(ctx.tool("csx"))
            .args(["secret", "device", "pair"])
            .arg(s.device.as_ref().unwrap())
            .arg(s.sas.as_ref().unwrap())
            .status()?
            .success(),
        "Pairing rejected. Verify the device SAS and owner vault"
    );
    Ok(())
}
pub fn endpoints(ctx: &Home, st: &State) {
    println!(
        "Release source {}",
        st.origin.split('/').take(3).collect::<Vec<_>>().join("/")
    );
    if !st.team.is_empty() {
        println!("Nexus {}", st.team)
    }
    if st.profile == Some(Profile::Full) {
        for (n, p) in SERVICES {
            println!("{n} 127.0.0.1:{p}");
        }
        println!("Models https://huggingface.co (prepare only)");
        if st.docker {
            println!("PostgreSQL 127.0.0.1:15432")
        } else {
            let raw = fs::read_to_string(ctx.base.join("postgres")).unwrap_or_default();
            println!(
                "PostgreSQL {}",
                db_host(&raw).unwrap_or("external (private configuration)")
            )
        }
    }
}

fn db_host(url: &str) -> Option<&str> {
    let (_, body) = url.split_once("://")?;
    let host = body.split(['/', '?', '#']).next()?.rsplit('@').next()?;
    (!host.is_empty()
        && host
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:[]".contains(&b)))
    .then_some(host)
}
#[test]
fn private_database_address() {
    assert_eq!(
        db_host("postgres://name:private@localhost:1234/db?token=private"),
        Some("localhost:1234")
    );
    assert_eq!(db_host("postgres://user@/db"), None);
}
