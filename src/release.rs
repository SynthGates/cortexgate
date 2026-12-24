use super::*;
pub(crate) fn target() -> String {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => "macos-arm64".into(),
        (os, arch) => format!("{os}-{arch}"),
    }
}

const BASE: &str = "https://github.com/SynthGates/cortexgate/releases/download";
const TAG: &str = concat!("v", env!("CARGO_PKG_VERSION"));
const CORE: [&str; 5] = ["cortexgate", "csx", "nx", "cortex-config", "latticed"];
const FULL: [&str; 4] = [
    "nexus-server",
    "atlasd",
    "cortex-microd",
    "cortex-secret-brokerd",
];

fn fetch(url: &str, path: &Path, max: u64) -> Result<()> {
    let mut c = Command::new(if cfg!(windows) {
        "curl.exe"
    } else {
        "/usr/bin/curl"
    });
    c.args([
        "-q",
        "--fail",
        "--silent",
        "--show-error",
        "--globoff",
        "--max-time",
        "240",
        "--max-filesize",
        &max.to_string(),
    ]);
    if url.starts_with("https://") {
        c.args(["--proto", "=https", "--proto-redir", "=https", "--location"]);
    } else {
        c.args(["--noproxy", "*", "--proto", "=http"]);
    }
    ensure!(
        c.arg("-o").arg(path).arg(url).status()?.success() && path.metadata()?.len() <= max,
        "Download failed. Check release availability and network reachability"
    );
    Ok(())
}
fn verify(dir: &Path, tag: &str, target: &str) -> Result<BTreeMap<String, String>> {
    let manifest = dir.join("SHA256SUMS");
    let allowed = dir.join("signers");
    fs::write(&allowed, include_str!("../release.signers"))?;
    let result = Command::new(if cfg!(windows) {
        "ssh-keygen.exe"
    } else {
        "/usr/bin/ssh-keygen"
    })
    .args([
        "-Y",
        "verify",
        "-q",
        "-I",
        "cortex-release",
        "-n",
        "cortexgate-release-v1",
        "-f",
    ])
    .arg(allowed)
    .arg("-s")
    .arg(dir.join("SHA256SUMS.sig"))
    .stdin(fs::File::open(&manifest)?)
    .status()
    .context("Install OpenSSH with ssh-keygen -Y support")?;
    ensure!(result.success(), "Ed25519 release signature rejected");
    let text = fs::read_to_string(manifest)?;
    parse_manifest(&text, tag, target)
}
pub(super) fn parse_manifest(
    text: &str,
    tag: &str,
    target: &str,
) -> Result<BTreeMap<String, String>> {
    let mut lines = text.lines();
    ensure!(
        lines.next() == Some(format!("cortexgate-release-v1 {tag} {target}").as_str()),
        "Wrong version or target"
    );
    let mut entries = BTreeMap::new();
    for line in lines {
        let (hash, name) = line.split_once("  ").context("Invalid checksum record")?;
        ensure!(
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
                && !name.is_empty()
                && !name.starts_with('.')
                && !name.ends_with('.')
                && name
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.".contains(&c))
                && entries.insert(name.to_owned(), hash.into()).is_none(),
            "Duplicate or malformed checksum"
        );
    }
    Ok(entries)
}
fn valid_origin(s: &str) -> bool {
    if s.contains(['?', '#', '@', '\\']) || s.chars().any(char::is_whitespace) {
        return false;
    }
    if let Some(rest) = s.strip_prefix("http://127.0.0.1:") {
        return rest
            .split('/')
            .next()
            .is_some_and(|v| v.parse::<u16>().is_ok_and(|v| v > 0));
    }
    s.starts_with("https://") && s.len() > 8
}
fn path_config(ctx: &Home, files: &mut WriteSet) -> Result<()> {
    let paths = if cfg!(windows) {
        vec!["Documents/PowerShell/Microsoft.PowerShell_profile.ps1"]
    } else {
        vec![".bashrc", ".zshrc"]
    };
    for p in paths {
        let path = ctx.home.join(p);
        ctx.check(&path)?;
        let mut s = if path.exists() {
            fs::read_to_string(&path)?
        } else {
            String::new()
        };
        if !s.contains("# CortexGate PATH") {
            s.push_str("\n# CortexGate PATH\n");
            s.push_str(if cfg!(windows) {
                r#"$env:Path = "$HOME\.local\bin;$env:Path"
"#
            } else {
                "export PATH=\"$HOME/.local/bin:$PATH\"\n"
            });
            files.add(path, s.into_bytes(), "path");
        }
    }
    Ok(())
}
pub fn install(ctx: &Home, st: &mut State, s: Setup, upgrade: bool) -> Result<()> {
    let profile = s.profile.context("Choose an installation profile")?;
    ensure!(
        st.profile.is_none_or(|p| p == profile),
        "Back up and uninstall before changing install profile"
    );
    let origin = s
        .url
        .as_deref()
        .unwrap_or(if st.origin.is_empty() {
            BASE
        } else {
            &st.origin
        })
        .trim_end_matches('/')
        .to_owned();
    let tag = s
        .tag
        .as_deref()
        .unwrap_or(if upgrade || st.tag.is_empty() {
            TAG
        } else {
            &st.tag
        })
        .to_owned();
    ensure!(
        valid_origin(&origin)
            && tag.starts_with('v')
            && tag
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c)),
        "Use an HTTPS release base or a numeric loopback fixture and a version tag"
    );
    let target = target();
    let stage = tempfile::tempdir()?;
    let dir = stage.path();
    let get = |name: &str, max| {
        fetch(
            &format!("{origin}/{tag}/{target}-{name}"),
            &dir.join(name),
            max,
        )
    };
    for name in ["SHA256SUMS", "SHA256SUMS.sig"] {
        get(name, 65536)?;
    }
    let entries = verify(dir, &tag, &target)?;
    let mut writes = WriteSet(BTreeMap::new());
    let mut names = CORE.to_vec();
    if profile == Profile::Full {
        names.extend(FULL)
    }
    for name in &names {
        let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        let expected = entries
            .get(&file)
            .with_context(|| format!("Missing {file} in signed release"))?;
        get(&file, 512 * 1024 * 1024)?;
        ensure!(
            &digest(&dir.join(&file))? == expected,
            "SHA-256 mismatch for {file}"
        );
    }
    let identity = platform::identity(s.identity.as_ref().or(st.identity.as_ref()))?;
    for name in &names {
        let file = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
        if let Some(id) = &identity {
            platform::sign(&file, id)?;
        }
        writes.add(ctx.tool(name), fs::read(file)?, "bin");
    }
    path_config(ctx, &mut writes)?;
    if profile == Profile::Full {
        platform::plan(ctx, &s, &mut writes)?;
    }
    if profile == Profile::Team && st.profile.is_none() {
        platform::team_plan(ctx, &s)?;
    }
    if st.profile == Some(profile)
        && st.origin == origin
        && st.tag == tag
        && identity == st.identity
        && writes.0.iter().all(|(p, (bytes, _, _))| {
            st.files.contains_key(p) && fs::read(p).is_ok_and(|v| v == *bytes)
        })
        && st
            .files
            .iter()
            .all(|(p, e)| ctx.matches(p, e).unwrap_or(false))
        && (profile != Profile::Full || platform::ready())
    {
        println!("Already verified {tag}");
        return Ok(());
    }
    let mut paths: Vec<_> = writes.0.keys().cloned().collect();
    if profile == Profile::Team {
        paths.push(ctx.home.join(".config/cortex/nexus.json"));
    }
    let previous = st.clone();
    let r = ctx.transaction(st, paths, |state, backup, paths| {
        writes.apply(ctx, state, backup, paths)?;
        state.profile = Some(profile);
        state.tag = tag;
        state.origin = origin;
        state.identity = identity;
        for tool in ["csx", "nx", "cortexgate"] {
            let output = Command::new(ctx.tool(tool)).arg("--version").output()?;
            ensure!(
                output.status.success() && !output.stdout.is_empty(),
                "{tool} health check failed. Restoring previous release"
            );
        }
        if profile == Profile::Full {
            platform::provision(ctx, state, &s)?;
        }
        if profile == Profile::Team && previous.profile.is_none() {
            platform::team(ctx, state, &s, backup, paths)?;
        }
        ctx.save(state)
    });
    if r.is_err() && profile == Profile::Full {
        platform::recover(ctx, &previous)?;
    }
    r?;
    println!(
        "Installed {profile:?} {}. Open a new terminal or use {}",
        st.tag,
        ctx.bin.display()
    );
    Ok(())
}
#[test]
fn origin_boundaries() {
    for u in [
        "http://localhost:123",
        "http://127.0.0.1:5@evil",
        "file:///tmp",
        "https://a?token=x",
    ] {
        assert!(!valid_origin(u));
    }
    assert!(valid_origin("http://127.0.0.1:8080"));
}

#[test]
fn manifest_requires_unique_flat_asset_names() {
    let header = "cortexgate-release-v1 v1 macos-aarch64";
    let hash = "a".repeat(64);
    let parse = |rows: &str| parse_manifest(&format!("{header}\n{rows}"), "v1", "macos-aarch64");
    for name in [
        "", ".", "..", "../csx", "dir/csx", r"..\csx", "/csx", "csx.", "x:csx", "a b", "a%2fb",
    ] {
        assert!(parse(&format!("{hash}  {name}")).is_err(), "{name}");
    }
    let row = format!("{hash}  cortexgate.exe");
    assert!(parse(&row).is_ok());
    assert!(parse(&format!("{row}\n{row}")).is_err());
}
