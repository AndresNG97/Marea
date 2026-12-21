use std::{env, path::PathBuf};

/// `MAREA_HOME` points the whole app at another folder (tests, second library).
pub fn home() -> PathBuf {
    if let Some(home) = env::var_os("MAREA_HOME") {
        return home.into();
    }
    PathBuf::from(env::var_os("USERPROFILE").unwrap_or_default()).join("Documents").join("Marea")
}

pub fn library() -> PathBuf {
    home().join("library")
}
