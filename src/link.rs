// SPDX-License-Identifier: MPL-2.0
//! Transport shared with the public stdio adapter. One editor holds the project lease.
//! Decode only complete, bounded requests, and never mutate from a file-watcher thread.
mod mailbox;
use crate::{model::*, project_io::atomic_write};
use anyhow::{Context, Result, ensure};
pub use mailbox::review_dir;
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    fs::{self, File, OpenOptions},
    io::Read,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub struct Link {
    project: PathBuf,
    root: PathBuf,
    prefix: PathBuf,
    session: String,
    _lease: File,
}
#[derive(Deserialize)]
struct Packet {
    id: String,
    expires: u64,
    command: String,
}
pub struct Request {
    pub id: String,
    pub body: Value,
}
fn check(path: &Path) -> Result<()> {
    let md = match path.symlink_metadata() {
        Ok(md) => md,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e).context("Cannot inspect the MCP path"),
    };
    ensure!(!md.is_symlink(), "A project link cannot be redirected");
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        ensure!(
            md.file_attributes() & 0x400 == 0,
            "Project link cannot point at a reparse point"
        );
    }
    Ok(())
}
pub fn session_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
impl Link {
    pub fn start(project: &Path) -> Result<Self> {
        let project = project.canonicalize()?;
        let root = mailbox::directory(&project)?;
        Self::acquire(project, root)
    }
    fn acquire(project: PathBuf, root: PathBuf) -> Result<Self> {
        let owner = root.join("owner");
        check(&owner)?;
        let mut opts = OpenOptions::new();
        opts.create(true).truncate(false).read(true).write(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            opts.share_mode(0).custom_flags(0x00200000);
        }
        let lease = opts
            .open(owner)
            .context("MCP is already active in another window")?;
        lease
            .try_lock()
            .context("Another session has this project open")?;
        let session = session_id();
        let prefix = root.join(&session);
        let stamp = root.join("session");
        check(&stamp)?;
        atomic_write(&stamp, session.as_bytes())?;
        Ok(Self {
            project,
            root,
            prefix,
            session,
            _lease: lease,
        })
    }
    pub fn matches(&self, root: &Path) -> bool {
        self.project == root
    }
    pub fn connected(&self) -> bool {
        self.prefix
            .with_extension("alive")
            .symlink_metadata()
            .and_then(|md| md.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|x| x < Duration::from_secs(4))
    }
    pub fn read(&self) -> Result<Option<Request>> {
        let path = self.prefix.with_extension("request");
        check(&self.root)?;
        if !path.try_exists()? {
            return Ok(None);
        }
        check(&path)?;
        let mut bytes = Vec::new();
        File::open(&path)?.take(131073).read_to_end(&mut bytes)?;
        fs::remove_file(&path)?;
        ensure!(bytes.len() <= 131072, "Oversized request");
        let packet: Packet = serde_json::from_slice(&bytes)?;
        ensure!(
            packet.id.len() == 32 && packet.id.bytes().all(|b| b.is_ascii_hexdigit()),
            "Malformed request ID"
        );
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;
        if packet.expires <= now || packet.expires > now + 30000 {
            self.write(
                &packet.id,
                &json!({"ok":false,"error":"Expired request. Read the context again."}),
            )?;
            return Ok(None);
        }
        let body: Value = serde_json::from_str(&packet.command)?;
        ensure!(!s(&body, "op").is_empty(), "Missing operation");
        Ok(Some(Request { id: packet.id, body }))
    }
    pub fn write(&self, id: &str, body: &Value) -> Result<()> {
        check(&self.root)?;
        let p = self.prefix.with_extension("reply");
        check(&p)?;
        let mut buf = format!("{id}\n").into_bytes();
        serde_json::to_writer(&mut buf, body)?;
        if buf.len() > 4 * 1024 * 1024 {
            buf=format!("{id}\n{{\"ok\":false,\"error\":\"Response above 4 MiB. Request a smaller range or fewer properties.\"}}").into_bytes();
        }
        atomic_write(&p, &buf)
    }
}
impl Drop for Link {
    fn drop(&mut self) {
        if check(&self.root).is_err() {
            return;
        }
        let stamp = self.root.join("session");
        if check(&stamp).is_ok() && fs::read_to_string(&stamp).is_ok_and(|v| v == self.session) {
            let _ = fs::remove_file(stamp);
        }
        for suffix in ["request", "reply", "alive", "writer", "client"] {
            let _ = fs::remove_file(self.prefix.with_extension(suffix));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lease_and_session_end_without_touching_shared_files() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let project = temp.path().join("project");
        let inbox = temp.path().join("profile");
        fs::create_dir(&project)?;
        fs::create_dir(&inbox)?;
        let shared = project.join(".mvstudio-link");
        fs::create_dir(&shared)?;
        fs::write(shared.join("session"), b"unrelated")?;
        let link = Link::acquire(project.clone(), inbox.clone())?;
        assert!(link.matches(&project));
        assert!(!link.matches(&inbox));
        assert!(Link::acquire(project.clone(), inbox.clone()).is_err());
        assert_eq!(fs::read_to_string(inbox.join("session"))?, link.session);
        link.write(&session_id(), &json!({"ok":true}))?;
        let reply = link.prefix.with_extension("reply");
        assert!(reply.exists());
        drop(link);
        assert!(!reply.exists());
        assert!(!inbox.join("session").exists());
        assert!(Link::acquire(project, inbox).is_ok());
        assert_eq!(fs::read_to_string(shared.join("session"))?, "unrelated");
        assert_eq!(fs::read_dir(shared)?.count(), 1);
        Ok(())
    }
}
