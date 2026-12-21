use std::{
    fs::File,
    io::{BufWriter, Read, Write},
    path::Path,
    sync::LazyLock,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use marea_core::ports::Progress;
use ureq::Agent;

static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .user_agent(concat!("Marea/", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .build()
        .into()
});

const PAGE_LIMIT: u64 = 16 * 1024 * 1024;

pub fn text(url: &str) -> Result<String> {
    let mut response = AGENT.get(url).call().context("No hay conexión con la página")?;
    response.body_mut().with_config().limit(PAGE_LIMIT).read_to_string().context("La página no respondió bien")
}

pub fn bytes(url: &str) -> Result<Vec<u8>> {
    let mut response = AGENT.get(url).call().context("No hay conexión con la página")?;
    Ok(response.body_mut().with_config().limit(PAGE_LIMIT).read_to_vec()?)
}

pub fn download(url: &str, output: &Path, progress: Progress) -> Result<()> {
    let response = AGENT.get(url).call().context("No se pudo iniciar la descarga")?;
    let total = response.body().content_length();
    let mut reader = response.into_body().into_reader();
    let mut file = BufWriter::new(File::create(output)?);
    let (mut buffer, mut done) = (vec![0u8; 128 * 1024], 0u64);
    loop {
        let read = reader.read(&mut buffer).context("La descarga se cortó")?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        done += read as u64;
        if !progress(total.map_or(0.0, |t| done as f32 / t.max(1) as f32)) {
            bail!("Descarga cancelada");
        }
    }
    if total.is_some_and(|t| t != done) {
        bail!("La descarga llegó incompleta");
    }
    Ok(file.flush()?)
}

/// The text between two marks, and what follows it.
pub fn between<'a>(text: &'a str, start: &str, end: &str) -> Option<(&'a str, &'a str)> {
    let (_, rest) = text.split_once(start)?;
    rest.split_once(end)
}

/// Pages escape a handful of characters in titles; nothing more is needed here.
pub fn unescape(text: &str) -> String {
    [("&#x27;", "'"), ("&#39;", "'"), ("&quot;", "\""), ("&lt;", "<"), ("&gt;", ">"), ("&amp;", "&")]
        .iter()
        .fold(text.trim().to_owned(), |t, (from, to)| t.replace(from, to))
}

pub fn encode(text: &str) -> String {
    text.trim()
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            b' ' => "+".into(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
