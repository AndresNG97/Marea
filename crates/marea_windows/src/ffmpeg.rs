//! Optional: when ffmpeg is installed, formats Windows cannot play become H.264.

use std::{env, path::{Path, PathBuf}};

use anyhow::{Context, Result, ensure};
use marea_core::ports::VideoConverter;

use crate::process::quiet_command;

pub struct Ffmpeg {
    program: PathBuf,
}

impl Ffmpeg {
    pub fn find() -> Option<Self> {
        env::split_paths(&env::var_os("PATH")?).map(|f| f.join("ffmpeg.exe")).find(|p| p.is_file()).map(|program| Self { program })
    }
}

impl VideoConverter for Ffmpeg {
    fn convert(&self, input: &Path, output: &Path) -> Result<()> {
        let result = quiet_command(&self.program)
            .args(["-y", "-v", "error", "-i"])
            .arg(input)
            .args(["-an", "-c:v", "libx264", "-preset", "medium", "-crf", "17", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .arg(output)
            .output()
            .context("No se pudo abrir ffmpeg")?;
        ensure!(result.status.success(), "No se pudo convertir el vídeo: {}", String::from_utf8_lossy(&result.stderr).trim());
        Ok(())
    }
}
