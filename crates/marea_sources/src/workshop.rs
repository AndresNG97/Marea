//! Searches the Steam Workshop. Downloading stays in Steam's hands: the user subscribes there
//! and the wallpaper shows up on disk.

use anyhow::{Result, ensure};
use marea_core::ports::{CatalogItem, CatalogPage};
use serde_json::Value;

use crate::{
    http::{self, encode},
    wallpaper_engine::APP_ID,
};

const ITEM_START: &str = r#"{\"publishedfileid\":"#;

pub fn search(text: &str, cursor: Option<&str>) -> Result<CatalogPage> {
    let page: u32 = cursor.and_then(|c| c.parse().ok()).unwrap_or(1);
    let order = if text.trim().is_empty() { "trend" } else { "textsearch" };
    let html = http::text(&format!(
        "https://steamcommunity.com/workshop/browse/?appid={APP_ID}&searchtext={}&browsesort={order}\
         &section=readytouseitems&requiredtags%5B%5D=Everyone&p={page}",
        encode(text)
    ))?;
    let items = parse_items(&html);
    ensure!(!items.is_empty() || page > 1 || html.contains(APP_ID), "Steam no respondió como se esperaba");
    let next = (!items.is_empty()).then(|| (page + 1).to_string());
    Ok(CatalogPage { items, next })
}

/// Opens in the Steam client, where the user is already signed in.
pub fn steam_link(item: &CatalogItem) -> String {
    format!("steam://openurl/{}", item.page_url)
}

/// The page carries its data as JSON inside a JavaScript string.
fn parse_items(html: &str) -> Vec<CatalogItem> {
    let Some(start) = html.find(ITEM_START) else { return Vec::new() };
    let literal = string_literal(&html[start..]);
    let Ok(Value::String(json)) = serde_json::from_str(&format!("\"{literal}\"")) else { return Vec::new() };
    let mut items: Vec<CatalogItem> = Vec::new();
    for (at, _) in json.match_indices(r#"{"publishedfileid":"#) {
        let Some(Ok(item)) = serde_json::Deserializer::from_str(&json[at..]).into_iter::<Value>().next() else { continue };
        let text = |key: &str| item.get(key).and_then(Value::as_str).unwrap_or_default();
        let page_url = format!("https://steamcommunity.com/sharedfiles/filedetails/?id={}", text("publishedfileid"));
        if text("title").is_empty() || text("preview_url").is_empty() || items.iter().any(|i| i.page_url == page_url) {
            continue;
        }
        let kind = item["tags"].as_array().into_iter().flatten().filter_map(|t| t["tag"].as_str()).find_map(|tag| match tag {
            "Video" => Some("Vídeo"),
            "Scene" => Some("Escena"),
            "Web" => Some("Web"),
            _ => None,
        });
        items.push(CatalogItem {
            title: text("title").trim().to_owned(),
            preview_url: format!("{}?imw=480&imh=270&ima=fit&impolicy=Letterbox", text("preview_url")),
            page_url,
            badge: kind.map(str::to_owned),
        });
    }
    items
}

/// Everything up to the quote that closes the string.
fn string_literal(text: &str) -> &str {
    let mut escaped = false;
    for (at, byte) in text.bytes().enumerate() {
        match byte {
            _ if escaped => escaped = false,
            b'\\' => escaped = true,
            b'"' => return &text[..at],
            _ => {}
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_are_read_from_the_embedded_data() {
        let html = r#"<script>window.data = "x{\"publishedfileid\":\"42\",\"preview_url\":\"https:\/\/img\/a\/\",\"title\":\"The \\\"Cat\\\"\",\"tags\":[{\"tag\":\"Scene\"}]},{\"publishedfileid\":\"43\",\"title\":\"\"}]";</script> "other""#;
        let items = parse_items(html);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "The \"Cat\"");
        assert_eq!(items[0].badge.as_deref(), Some("Escena"));
        assert_eq!(steam_link(&items[0]), "steam://openurl/https://steamcommunity.com/sharedfiles/filedetails/?id=42");
    }
}
