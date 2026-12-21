use anyhow::Result;

/// The bytes of a preview, in whatever format the site serves it.
pub fn fetch(url: &str) -> Result<Vec<u8>> {
    crate::http::bytes(url)
}
