use super::*;
use serde_json::Value;
use std::time::{Duration, Instant};
use toml_edit::{DocumentMut, Table};

pub fn csx(ctx: &Home) -> Result<PathBuf> {
    let sibling = std::env::current_exe()?.with_file_name(ctx.tool("csx").file_name().unwrap());
    let bin = if sibling.starts_with(ctx.home.join(".local/opt/cortexgate")) && sibling.is_file() {
        sibling
    } else {
        ctx.tool("csx")
    };
    ensure!(
        bin.is_file(),
        "Install the CLI profile before configuring providers"
    );
    Ok(bin)
}
pub fn require_owner() -> Result<()> {
    ensure!(
        ["CSX_PERMIT_DENY", "CI", "CSX_DELEGATE_DEPTH"]
            .iter()
            .all(|k| std::env::var_os(k).is_none()),
        "[OS-PERM-BLOCKED] Owner session required"
    );
    Ok(())
}
pub fn permit(ctx: &Home, op: &[&str]) -> Result<()> {
    require_owner()?;
    let result = Command::new(csx(ctx)?)
        .arg("permit")
        .args(op)
        .env_remove("SUDO_ASKPASS")
        .stdin(Stdio::null())
        .output()?;
    ensure!(
        result.status.success(),
        "[OS-PERM-BLOCKED] Check csx permit setup and your OS authorization backend"
    );
    Ok(())
}
pub fn installed(name: &str) -> Option<PathBuf> {
    std::env::split_paths(&std::env::var_os("PATH")?)
        .filter(|d| d.is_absolute())
        .map(|d| d.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
}
pub fn probe(mut c: Command) -> bool {
    let Ok(mut child) = c
        .env_remove("SUDO_ASKPASS")
        .env("CSX_PERMIT_DENY", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(4) {
        match child.try_wait() {
            Ok(Some(s)) => return s.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(35)),
            Err(_) => break,
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    false
}
pub struct Stage {
    dir: tempfile::TempDir,
    pub audit: Value,
}
impl Stage {
    pub fn new(ctx: &Home, sync: bool) -> Result<Self> {
        let dir = tempfile::tempdir()?;
        let bin = csx(ctx)?;
        let canonical = dir.path().canonicalize()?;
        let temp = canonical.as_path();
        let run = |args: &[&str]| -> Result<Vec<u8>> {
            let cwd = if args.starts_with(&["config", "sync"]) {
                temp.join(args[3])
            } else {
                temp.to_path_buf()
            };
            fs::create_dir_all(&cwd)?;
            let result = Command::new(&bin)
                .current_dir(cwd)
                .env_clear()
                .env("HOME", temp)
                .env("USERPROFILE", temp)
                .env("PATH", std::env::var_os("PATH").unwrap_or_default())
                .env("CSX_PERMIT_DENY", "1")
                .args(args)
                .stdin(Stdio::null())
                .output()?;
            ensure!(
                result.status.success(),
                "Staging csx {} failed. Check CLI and config versions",
                args.join(" ")
            );
            Ok(result.stdout)
        };
        if sync {
            run(&["init", "--provider", "all", "--global"])?;
            for name in ["codex", "agy"] {
                if installed(name).is_some() {
                    run(&["config", "sync", "--target", name])?;
                    run(&["config", "sync", "--target", name, "--check"])?;
                }
            }
        }
        let audit = serde_json::from_slice(&run(&["config", "audit"])?)?;
        Ok(Self { dir, audit })
    }
    fn read(&self, name: &str) -> Result<String> {
        fs::read_to_string(self.dir.path().join(name))
            .with_context(|| format!("Missing staged {name}"))
    }
}
fn merge(a: &mut Value, b: Value) -> Result<()> {
    match (a, b) {
        (Value::Object(map), Value::Object(add)) => {
            for (k, v) in add {
                if let Some(old) = map.get_mut(&k) {
                    merge(old, v)?
                } else {
                    map.insert(k, v);
                }
            }
        }
        (Value::Array(arr), Value::Array(add)) => {
            for v in add {
                if !arr.contains(&v) {
                    arr.push(v)
                }
            }
        }
        (a, b) => ensure!(*a == b, "Custom hook conflict. Review your hooks first"),
    }
    Ok(())
}
fn fill(a: &mut Table, b: &Table) {
    for (k, v) in b.iter() {
        if let Some(old) = a.get_mut(k) {
            if let (Some(t), Some(src)) = (old.as_table_mut(), v.as_table()) {
                fill(t, src)
            }
        } else {
            a.insert(k, v.clone());
        }
    }
}
fn combine(name: &str, old: &str, new: &str) -> Result<String> {
    if old.is_empty() || old == new {
        return Ok(new.into());
    }
    if name.ends_with(".json") {
        let mut obj: Value = serde_json::from_str(old)?;
        let before = obj.clone();
        merge(&mut obj, serde_json::from_str(new)?)?;
        return Ok(if obj == before {
            old.into()
        } else {
            serde_json::to_string_pretty(&obj)?
        });
    }
    if name.ends_with(".toml") {
        let mut doc = old.parse::<DocumentMut>()?;
        fill(doc.as_table_mut(), new.parse::<DocumentMut>()?.as_table());
        return Ok(doc.to_string());
    }
    if name.ends_with("AGENTS.md") || name.ends_with("GEMINI.md") {
        let begin = new.lines().next().context("Missing start marker")?;
        let end = new.lines().last().context("Missing end marker")?;
        ensure!(
            begin.starts_with("<!-- csx-") && end.ends_with("-end -->"),
            "Review provider template markers"
        );
        if !old.contains(begin) && !old.contains(end) {
            return Ok(format!("{old}\n{new}"));
        }
        ensure!(
            old.matches(begin).count() == 1 && old.matches(end).count() == 1,
            "Ambiguous provider markers"
        );
        let (before, rest) = old.split_once(begin).unwrap();
        let (_, after) = rest.split_once(end).context("Damaged provider markers")?;
        return Ok(format!("{before}{}{after}", new.trim_end()));
    }
    println!("Keeping existing {name}");
    Ok(old.into())
}
fn schedule(ctx: &Home, writes: &mut WriteSet, name: &str, new: &str) -> Result<()> {
    let path = ctx.home.join(name);
    ctx.check(&path)?;
    let old = if path.try_exists()? {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };
    let next =
        combine(name, &old, new).with_context(|| format!("No changes made. Review {name}"))?;
    if old != next {
        writes.add(path, next.into_bytes(), "provider")
    }
    Ok(())
}
pub fn setup(ctx: &Home, st: &mut State, enable: bool) -> Result<()> {
    if enable {
        permit(ctx, &["setup"])?
    }
    for (path, entry) in &st.files {
        if entry.kind == "bin" && path == &ctx.tool("csx") {
            ensure!(
                ctx.matches(path, entry)?,
                "Restore verified csx before running provider setup"
            )
        }
    }
    let stage = Stage::new(ctx, true)?;
    let mut writes = WriteSet(BTreeMap::new());
    let mut files = vec![".config/cortex/local.machine.toml"];
    if installed("codex").is_some() {
        files.extend([
            ".codex/AGENTS.md",
            ".codex/hooks.json",
            ".codex/skills/cortex-source/SKILL.md",
            ".codex/rules/csx.rules",
        ])
    }
    if installed("agy").is_some() {
        files.extend([
            ".gemini/GEMINI.md",
            ".gemini/config/hooks.json",
            ".gemini/config/skills/cortex-source/SKILL.md",
        ])
    }
    if files.len() > 1 {
        for skill in [
            "cortex-source",
            "nexus-second-brain",
            "browser-qa-flow",
            "db-safe-inspect",
            "sec-and-ops-distill",
        ] {
            let name = format!(".agents/skills/{skill}/SKILL.md");
            schedule(ctx, &mut writes, &name, &stage.read(&name)?)?
        }
    }
    for name in files {
        schedule(ctx, &mut writes, name, &stage.read(name)?)?
    }
    schedule(
        ctx,
        &mut writes,
        ".config/cortex/delegates.toml",
        "auto_delegate = false\n",
    )?;
    if enable {
        let policy = ctx.home.join(".config/cortex/permit.json");
        ctx.check(&policy)?;
        let bytes = b"{\"mode\":\"owner-confirmation\"}\n";
        if !policy.try_exists()? {
            writes.add(policy, bytes.to_vec(), "permit")
        }
    }
    let verify = || -> Result<()> {
        if enable {
            permit(ctx, &["verify"])?;
            permit(ctx, &["precheck", "/usr/bin/id", "-u"])?;
        }
        Ok(())
    };
    if writes.0.is_empty() {
        verify()?;
        println!("Provider setup unchanged")
    } else {
        ctx.transaction(
            st,
            writes.0.keys().cloned().collect(),
            |state, dir, paths| {
                writes.apply(ctx, state, dir, paths)?;
                verify()?;
                ctx.save(state)?;
                println!(
                    "{} files updated. Backup {}",
                    paths.len(),
                    dir.file_name().unwrap().to_string_lossy()
                );
                Ok(())
            },
        )?;
    }
    crate::calibration::report(ctx, &stage);
    println!("Next run cortexgate doctor --verify-plugins, then cortexgate calibrate");
    Ok(())
}
