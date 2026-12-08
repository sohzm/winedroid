use std::ffi::CString;
use std::sync::{Mutex, MutexGuard};

use rusqlite::{Connection, OpenFlags};

use crate::capability_fs::Directory;

static PROCESS_SQLITE_LOCK: Mutex<()> = Mutex::new(());

pub struct CapabilityConnection {
    connection: Option<Connection>,
}

impl CapabilityConnection {
    pub fn open(directory: Directory, database_leaf: CString) -> Result<Self, String> {
        let leaf = database_leaf.to_str().map_err(|e| e.to_string())?;
        let path = directory.path().join(leaf);
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let connection =
            Connection::open_with_flags(&path, flags).map_err(|error| error.to_string())?;
        Ok(Self {
            connection: Some(connection),
        })
    }

    pub fn connection(&self) -> &Connection {
        self.connection
            .as_ref()
            .expect("capability SQLite connection remains open")
    }
}

impl Drop for CapabilityConnection {
    fn drop(&mut self) {
        let _guard = process_lock();
        self.connection.take();
    }
}

pub fn process_lock() -> MutexGuard<'static, ()> {
    PROCESS_SQLITE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}
