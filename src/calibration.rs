use super::*;
use providers::{Stage, installed, probe};
const PROMPT: &str = "Inspect the repository and stack read-only, review csx config audit in isolation, choose a three-axis profile (solo-max-saving, team-strict or fast-prototype, provider and hardware), present a Draft Calibration Diff for provider_runtime and cortex-secret.toml without credentials, stop for explicit owner approval before any changes, then confirm green cortexgate doctor --verify-plugins and cortexgate doctor.";
fn plugin(ctx: &Home, name: &str) -> bool {
    let ids: &[&str] = if name == "codex" {
        &["openai.chatgpt"]
    } else {
        &["google.antigravity", "google.geminicodeassist"]
    };
    [
        ".vscode/extensions",
        ".antigravity/extensions",
        ".vscode-insiders/extensions",
    ]
    .iter()
    .any(|root| {
        fs::read_dir(ctx.home.join(root))
            .into_iter()
            .flatten()
            .flatten()
            .any(|entry| {
                let p = entry.path().join("package.json");
                if ctx.check(&p).is_err()
                    || !p
                        .metadata()
                        .is_ok_and(|m| m.is_file() && m.len() < 2_000_000)
                {
                    return false;
                }
                let Ok(v) =
                    fs::read(p).map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes))
                else {
                    return false;
                };
                let Ok(v) = v else { return false };
                let Some(publisher) = v["publisher"].as_str() else {
                    return false;
                };
                let Some(ext) = v["name"].as_str() else {
                    return false;
                };
                v["version"].as_str().is_some_and(|s| !s.is_empty())
                    && ids.contains(&format!("{publisher}.{ext}").to_lowercase().as_str())
            })
    })
}
fn hooks(ctx: &Home, name: &str) -> bool {
    let (file, key, events) = if name == "codex" {
        (
            ".codex/hooks.json",
            "hooks",
            [("SessionStart", "start"), ("Stop", "stop")],
        )
    } else {
        (
            ".gemini/config/hooks.json",
            "cortex-source",
            [("PreToolUse", "pre-tool"), ("PostToolUse", "post-tool")],
        )
    };
    let p = ctx.home.join(file);
    if ctx.check(&p).is_err()
        || !p
            .metadata()
            .is_ok_and(|m| m.is_file() && m.len() <= 2_000_000)
    {
        return false;
    }
    let Some(doc) = fs::read(p)
        .ok()
        .and_then(|raw| serde_json::from_slice::<serde_json::Value>(&raw).ok())
    else {
        return false;
    };
    if doc["disabled"] == true || doc[key]["disabled"] == true || installed("csx").is_none() {
        return false;
    }
    events.iter().all(|(event, stage)| {
        let expected = format!("csx hook {stage} --provider {name}");
        doc[key][event].as_array().is_some_and(|groups| {
            groups.iter().any(|group| {
                group["disabled"] != true
                    && group["hooks"].as_array().is_some_and(|list| {
                        list.iter().any(|entry| {
                            entry["disabled"] != true
                                && entry["type"] == "command"
                                && entry["command"].as_str() == Some(expected.as_str())
                        })
                    })
            })
        })
    })
}
pub fn plugins(ctx: &Home) -> Result<()> {
    let mut found = false;
    let mut ok = true;
    for (n, how) in [
        (
            "codex",
            "code --install-extension openai.chatgpt (https://developers.openai.com/codex/ide/)",
        ),
        (
            "agy",
            "Open Extensions, install Google Gemini Code Assist and reload the IDE (https://antigravity.google/docs/)",
        ),
    ] {
        if installed(n).is_none() {
            continue;
        }
        found = true;
        let configured = hooks(ctx, n);
        let extension = plugin(ctx, n);
        ok &= configured || extension;
        if configured {
            println!("{n} Cortex CLI hooks configured")
        } else {
            println!("{n} CLI hooks missing or incomplete. Run cortexgate setup providers")
        }
        if extension {
            println!("{n} IDE extension manifest found")
        } else {
            println!("{n} IDE extension not detected. Optional IDE manual step · {how}")
        }
    }
    ensure!(found, "Install Codex or AGY on PATH first");
    ensure!(
        ok,
        "Configure CLI hooks or install the IDE extension, then retry cortexgate doctor --verify-plugins"
    );
    Ok(())
}
fn service(ctx: &Home, name: &str) -> &'static str {
    let mac = cfg!(target_os = "macos");
    let dir = ctx.home.join(if mac {
        "Library/LaunchAgents"
    } else {
        ".config/systemd/user"
    });
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let f = e.file_name().to_string_lossy().into_owned();
        let Some(label) = f.strip_suffix(if mac { ".plist" } else { ".service" }) else {
            continue;
        };
        if label != name && !label.ends_with(&format!(".{name}")) {
            continue;
        }
        let cmd = if mac {
            let mut c = Command::new("/bin/launchctl");
            c.args(["list", label]);
            c
        } else {
            let mut c = Command::new("systemctl");
            c.args(["--user", "is-active", "--", &f]);
            c
        };
        return if probe(cmd) {
            "registered"
        } else {
            "unit present"
        };
    }
    if ctx.tool(name).is_file() || installed(name).is_some() {
        "binary only"
    } else {
        "absent"
    }
}
fn runtime<'a>(stage: &'a Stage, n: &str) -> &'a serde_json::Value {
    &stage.audit["diff"]["after"]["provider_runtime"][n]
}
pub fn report(ctx: &Home, stage: &Stage) {
    platform::signing_status();
    let warm = Path::new(".lattice/block_index.bin")
        .metadata()
        .is_ok_and(|m| m.is_file() && m.len() > 0);
    println!(
        "{} {} · {} logical CPUs · graph {} · microd {} · latticed {}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        std::thread::available_parallelism().map_or(1, usize::from),
        if warm { "index present" } else { "cold" },
        service(ctx, "cortex-microd"),
        service(ctx, "latticed")
    );
    for n in ["codex", "agy", "claude"] {
        let Some(path) = installed(n) else { continue };
        let version = stage.audit["provider_versions"][n]
            .as_str()
            .unwrap_or("unknown");
        if n == "claude" {
            println!("Claude {version} · basic adapter only, unchanged");
            continue;
        }
        let mut c = Command::new(path);
        c.current_dir(&ctx.home)
            .args(["login", if n == "codex" { "status" } else { "--status" }]);
        let auth = if probe(c) { "login OK" } else { "check login" };
        println!(
            "{n} {version} · {auth} · safe_wait {}s · IDE {}",
            runtime(stage, n)["safe_wait_secs"],
            if plugin(ctx, n) {
                "found"
            } else {
                "manual step"
            }
        );
    }
    println!(
        "Owner preflight {} · no automatic elevation",
        if providers::permit(ctx, &["verify"]).is_ok() {
            "verified"
        } else {
            "off or unavailable"
        }
    );
}
pub fn draft(ctx: &Home, st: &State, copy: bool) -> Result<()> {
    plugins(ctx)?;
    let stage = Stage::new(ctx, false)?;
    report(ctx, &stage);
    let stack = [
        "Cargo.toml",
        "package.json",
        "pyproject.toml",
        "go.mod",
        "pom.xml",
    ]
    .into_iter()
    .filter(|f| Path::new(f).is_file())
    .collect::<Vec<_>>();
    let profile = if st.profile == Some(Profile::Team) {
        "team-strict"
    } else if stack.is_empty() {
        "fast-prototype"
    } else {
        "solo-max-saving"
    };
    println!("Draft Calibration Diff · approval required · {profile} · {stack:?}");
    for name in ["codex", "agy"] {
        if installed(name).is_none() {
            continue;
        }
        let cfg = runtime(&stage, name);
        let wait = cfg["safe_wait_secs"]
            .as_u64()
            .context("Missing safe wait")?;
        let ttl = cfg["ttl_secs"].as_u64().context("Missing provider TTL")?;
        ensure!(wait > 0 && wait < ttl, "Invalid runtime bounds");
        println!("+ [provider_runtime.{name}]\n+ safe_wait_secs = {wait}\n+ ttl_secs = {ttl}");
    }
    println!(
        "cortex-secret.toml\n+ [secret]\n+ enabled = false\n+ allow_prod_broker = false\n{PROMPT}"
    );
    if copy {
        let mut c = Command::new(if cfg!(target_os = "macos") {
            "/usr/bin/pbcopy"
        } else if cfg!(windows) {
            "clip.exe"
        } else {
            "wl-copy"
        })
        .stdin(Stdio::piped())
        .spawn()?;
        c.stdin.take().unwrap().write_all(PROMPT.as_bytes())?;
        ensure!(c.wait()?.success(), "Copy the printed prompt manually");
    }
    Ok(())
}
