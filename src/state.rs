use super::*;
use sha2::{Digest, Sha256};
use std::fs::File;
pub struct Home {
    pub home: PathBuf,
    pub bin: PathBuf,
    pub base: PathBuf,
}
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct State {
    pub profile: Option<Profile>,
    pub tag: String,
    pub origin: String,
    pub files: BTreeMap<PathBuf, Entry>,
    pub team: String,
    pub identity: Option<String>,
    pub docker: bool,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    pub hash: String,
    pub kind: String,
    pub prior: Option<PathBuf>,
    pub executable: bool,
}
#[derive(Serialize, Deserialize)]
struct Saved {
    path: PathBuf,
    hash: Option<String>,
    executable: bool,
}

pub fn digest(path: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    io::copy(&mut File::open(path)?, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}
pub fn atomic(path: &Path, data: &[u8], executable: bool) -> Result<()> {
    let parent = path.parent().context("No parent")?;
    fs::create_dir_all(parent)?;
    let mut f = tempfile::NamedTempFile::new_in(parent)?;
    f.write_all(data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        f.as_file()
            .set_permissions(fs::Permissions::from_mode(if executable {
                0o755
            } else {
                0o600
            }))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    f.as_file().sync_all()?;
    f.persist(path)?;
    Ok(())
}
fn executable(p: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        p.metadata()
            .is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        p.extension().is_some_and(|e| e == "exe")
    }
}
impl Home {
    pub fn open() -> Result<Self> {
        let home = PathBuf::from(
            std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .context("Missing home directory")?,
        )
        .canonicalize()?;
        let ctx = Self {
            base: home.join(".config/cortex/gate"),
            bin: home.join(".local/bin"),
            home,
        };
        ctx.check(&ctx.base.join("state.json"))?;
        Ok(ctx)
    }
    pub fn tool(&self, n: &str) -> PathBuf {
        self.bin
            .join(format!("{}{}", n, std::env::consts::EXE_SUFFIX))
    }
    pub fn check(&self, p: &Path) -> Result<()> {
        ensure!(
            p.starts_with(&self.home)
                && p != self.home
                && !p
                    .components()
                    .any(|c| matches!(c, std::path::Component::ParentDir)),
            "Destination outside home"
        );
        for parent in p.ancestors().take_while(|x| *x != self.home) {
            ensure!(
                !parent.is_symlink(),
                "Refusing symlink {}",
                parent.display()
            );
        }
        ensure!(
            !p.try_exists()? || p.is_file(),
            "Expected a regular file at {}",
            p.display()
        );
        Ok(())
    }
    pub fn lock(&self) -> Result<File> {
        fs::create_dir_all(&self.base)?;
        let p = self.base.join("lock");
        self.check(&p)?;
        let f = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(p)?;
        f.try_lock()
            .context("Another CortexGate operation is running")?;
        let journal = self.base.join("pending");
        if journal.exists() {
            self.replay(&fs::read_to_string(&journal)?)?;
            fs::remove_file(journal)?;
        }
        Ok(f)
    }
    pub fn read(&self) -> Result<State> {
        let p = self.base.join("state.json");
        if !p.try_exists()? {
            return Ok(State::default());
        }
        let st: State = serde_json::from_slice(&fs::read(p)?)?;
        for p in st.files.keys() {
            self.check(p)?;
        }
        Ok(st)
    }
    pub fn matches(&self, p: &Path, e: &Entry) -> Result<bool> {
        self.check(p)?;
        Ok(p.is_file() && digest(p)? == e.hash && (!e.executable || executable(p)))
    }
    fn backups(&self) -> PathBuf {
        self.home.join(".config/cortex/backups")
    }
    pub fn snapshot<'a>(&self, paths: impl Iterator<Item = &'a PathBuf>) -> Result<PathBuf> {
        let id = format!(
            "{}-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)?
                .as_millis(),
            std::process::id()
        );
        let dir = self.backups().join(id);
        self.check(&dir.join("manifest.json"))?;
        fs::create_dir_all(self.backups())?;
        fs::create_dir(&dir)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        }
        let mut saved = Vec::new();
        for (i, p) in paths
            .cloned()
            .chain([self.base.join("state.json")])
            .enumerate()
        {
            let p = &p;
            self.check(p)?;
            let hash = if p.is_file() {
                let dest = dir.join(i.to_string());
                fs::copy(p, &dest)?;
                Some(digest(&dest)?)
            } else {
                None
            };
            saved.push(Saved {
                path: p.clone(),
                hash,
                executable: executable(p),
            });
        }
        atomic(
            &dir.join("manifest.json"),
            &serde_json::to_vec(&saved)?,
            false,
        )?;
        Ok(dir)
    }
    fn load(&self, id: &str) -> Result<Vec<Saved>> {
        ensure!(
            !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit() || c == b'-'),
            "Invalid snapshot ID"
        );
        let dir = self.backups().join(id);
        self.check(&dir.join("manifest.json"))?;
        let rows: Vec<Saved> = serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)?;
        for (i, f) in rows.iter().enumerate() {
            self.check(&f.path)?;
            if let Some(hash) = &f.hash {
                let p = dir.join(i.to_string());
                self.check(&p)?;
                ensure!(&digest(&p)? == hash, "Backup checksum mismatch");
            }
        }
        Ok(rows)
    }
    fn replay(&self, id: &str) -> Result<()> {
        for (i, f) in self.load(id)?.iter().enumerate() {
            if f.hash.is_some() {
                atomic(
                    &f.path,
                    &fs::read(self.backups().join(id).join(i.to_string()))?,
                    f.executable,
                )?
            } else if f.path.exists() {
                fs::remove_file(&f.path)?
            }
        }
        Ok(())
    }
    pub fn restore(&self, id: &str) -> Result<()> {
        let rows = self.load(id)?;
        let current = self.read()?;
        let mut paths: Vec<_> = rows.iter().map(|f| f.path.clone()).collect();
        paths.extend(current.files.keys().cloned());
        self.transaction(&mut current.clone(), paths, |_, _, _| {
            for (p, f) in &current.files {
                if !rows.iter().any(|r| &r.path == p) {
                    self.reset(p, f)?;
                }
            }
            self.replay(id)
        })
    }
    pub fn transaction<F>(&self, st: &mut State, mut paths: Vec<PathBuf>, f: F) -> Result<()>
    where
        F: FnOnce(&mut State, &Path, &[PathBuf]) -> Result<()>,
    {
        // Restoring an automatic backup must retain unrelated managed files too.
        paths.extend(st.files.keys().cloned());
        paths.retain(|p| p != &self.base.join("state.json"));
        paths.sort();
        paths.dedup();
        let dir = self.snapshot(paths.iter())?;
        let id = dir.file_name().unwrap().to_str().unwrap();
        let pending = self.base.join("pending");
        atomic(&pending, id.as_bytes(), false)?;
        let result = f(st, &dir, &paths);
        if result.is_err() {
            self.replay(id)
                .context("Recovery pending. Run cortexgate doctor to retry")?;
        }
        fs::remove_file(pending)?;
        result
    }
    pub fn save(&self, st: &State) -> Result<()> {
        atomic(
            &self.base.join("state.json"),
            &serde_json::to_vec_pretty(st)?,
            false,
        )
    }
    fn reset(&self, p: &Path, e: &Entry) -> Result<()> {
        if let Some(b) = &e.prior {
            self.check(b)?;
            atomic(p, &fs::read(b)?, executable(b))?
        } else if p.exists() {
            fs::remove_file(p)?
        }
        Ok(())
    }
    pub fn uninstall(&self, st: &State, providers: bool) -> Result<()> {
        for (p, e) in &st.files {
            ensure!(
                !p.exists() || self.matches(p, e)?,
                "Locally edited file preserved. Review {}",
                p.display()
            );
        }
        if st.profile == Some(Profile::Full) {
            platform::stop(self, st)?;
        }
        self.transaction(
            &mut st.clone(),
            st.files.keys().cloned().collect(),
            |_, _, _| {
                for (p, e) in &st.files {
                    if providers || e.kind != "provider" {
                        self.reset(p, e)?
                    }
                }
                let state = self.base.join("state.json");
                if state.exists() {
                    fs::remove_file(state)?;
                }
                Ok(())
            },
        )?;
        println!("Removed managed files. Private backups and database data retained.");
        Ok(())
    }
}
pub struct WriteSet(pub BTreeMap<PathBuf, (Vec<u8>, String, bool)>);
impl WriteSet {
    pub fn add(&mut self, p: PathBuf, data: Vec<u8>, kind: &str) {
        self.0.insert(p, (data, kind.into(), kind == "bin"));
    }
    pub fn apply(&self, ctx: &Home, st: &mut State, dir: &Path, paths: &[PathBuf]) -> Result<()> {
        for (p, (bytes, kind, exe)) in &self.0 {
            ctx.check(p)?;
            let hash = format!("{:x}", Sha256::digest(bytes));
            let old = st.files.get(p);
            if let Some(e) = old {
                ensure!(
                    !p.exists() || ctx.matches(p, e)?,
                    "Manual change preserved at {}",
                    p.display()
                );
                if e.hash == hash && p.exists() {
                    continue;
                }
            }
            let prior = match old {
                Some(e) => e.prior.clone(),
                None if p.exists() => Some(dir.join(paths.binary_search(p).unwrap().to_string())),
                _ => None,
            };
            atomic(p, bytes, *exe)?;
            let entry = Entry {
                hash,
                kind: kind.clone(),
                prior,
                executable: *exe,
            };
            ensure!(ctx.matches(p, &entry)?, "Post-install verification failed");
            st.files.insert(p.clone(), entry);
        }
        Ok(())
    }
}
