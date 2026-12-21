//! motionbgs.com: thousands of short looping videos, free to download.

use std::path::Path;

use anyhow::{Result, ensure};
use marea_core::ports::{Catalog, CatalogFilter, CatalogItem, CatalogPage, DownloadOption, Progress};

use crate::http::{self, between, encode, unescape};

const SITE: &str = "https://motionbgs.com";
const TOPICS: &[(&str, &str)] = &[
    ("Naturaleza", "nature"),
    ("Anime", "anime"),
    ("Atardecer", "sunset"),
    ("Lluvia", "rain"),
    ("Noche", "night"),
    ("Juegos", "games"),
    ("Espacio", "space"),
    ("Coches", "car"),
    ("Cyberpunk", "cyberpunk"),
    ("Gatos", "cat"),
    ("Nieve", "snow"),
    ("Samurái", "samurai"),
];

pub struct MotionBackgrounds;

impl Catalog for MotionBackgrounds {
    fn name(&self) -> &'static str {
        "MotionBGs"
    }

    fn topics(&self) -> &'static [(&'static str, &'static str)] {
        TOPICS
    }

    fn search(&self, filter: &CatalogFilter, cursor: Option<&str>) -> Result<CatalogPage> {
        let url = match (cursor, filter) {
            (Some(next), _) => next.to_owned(),
            (None, CatalogFilter::Latest) => format!("{SITE}/"),
            (None, CatalogFilter::Topic(topic)) => format!("{SITE}/tag:{topic}/"),
            (None, CatalogFilter::Text(text)) => format!("{SITE}/search?q={}", encode(text)),
        };
        let mut page = parse_page(&http::text(&url)?);
        // The front page loads the rest while scrolling and does not announce it.
        if *filter == CatalogFilter::Latest && page.next.is_none() && !page.items.is_empty() {
            let current: u32 = url.trim_end_matches('/').rsplit('/').next().and_then(|n| n.parse().ok()).unwrap_or(1);
            page.next = Some(format!("{SITE}/{}/", current + 1));
        }
        Ok(page)
    }

    fn downloads(&self, item: &CatalogItem) -> Result<Vec<DownloadOption>> {
        let options = parse_downloads(&http::text(&item.page_url)?);
        ensure!(!options.is_empty(), "Esta página no ofrece descarga");
        Ok(options)
    }

    fn download(&self, option: &DownloadOption, output: &Path, progress: Progress) -> Result<()> {
        http::download(&option.url, output, progress)
    }
}

fn parse_page(html: &str) -> CatalogPage {
    let mut items = Vec::new();
    for card in html.split("<a title=").skip(1) {
        let card = card.split("</a>").next().unwrap_or_default();
        let (Some((title, _)), Some((slug, _)), Some((image, _))) = (
            between(card, "class=ttl>", "<"),
            between(card, "href=/", ">"),
            between(card, "srcset=/i/c/546x308/", " "),
        ) else {
            continue;
        };
        items.push(CatalogItem {
            title: unescape(title),
            page_url: format!("{SITE}/{}", slug.trim()),
            preview_url: format!("{SITE}/i/c/546x308/{image}"),
            badge: between(card, "class=frm>", "<").map(|(badge, _)| badge.trim().to_owned()),
        });
    }
    let next = html
        .split("<link href=")
        .skip(1)
        .filter_map(|link| link.split_once('>'))
        .find(|(link, _)| link.ends_with(" rel=next"))
        .map(|(link, _)| link.trim_end_matches(" rel=next").trim_matches('"').to_owned())
        .filter(|url| url.starts_with(SITE));
    CatalogPage { items, next }
}

fn parse_downloads(html: &str) -> Vec<DownloadOption> {
    html.split("href=/dl/")
        .skip(1)
        .filter_map(|link| {
            let path = link.split([' ', '>']).next()?;
            let (quality, _) = between(link, "font-bold>", "<")?;
            let (size, _) = between(link, "(", ")")?;
            Some(DownloadOption {
                label: format!("{} · {}", quality.trim(), size.replace("Mb", " MB")),
                url: format!("{SITE}/dl/{path}"),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_and_next_page_are_read() {
        let html = r#"<link href=https://motionbgs.com/tag:sunset/ rel=canonical><link href=https://motionbgs.com/tag:sunset/2/ rel=next><div class=tmb><a title="Train live wallpaper" href=/train-at-sunset> <figure><picture><source media="x" srcset=/i/c/546x308/media/5/train.jpg.webp type=image/webp></picture></figure> <span class=ttl>Cat&#x27;s Train</span> <span class=frm> 4K </span> </a></div><a title="Menu" href=/about>About</a>"#;
        let page = parse_page(html);
        assert_eq!(page.next.as_deref(), Some("https://motionbgs.com/tag:sunset/2/"));
        assert_eq!(
            page.items,
            [CatalogItem {
                title: "Cat's Train".into(),
                page_url: "https://motionbgs.com/train-at-sunset".into(),
                preview_url: "https://motionbgs.com/i/c/546x308/media/5/train.jpg.webp".into(),
                badge: Some("4K".into()),
            }]
        );
    }

    #[test]
    fn download_links_are_read() {
        let html = r#"<a href=/dl/4k/5296 rel=nofollow target=_blank> <div class="text-lg mb-1"><span class=font-bold>4K</span> Wallpaper (11.1Mb)</div></a>"#;
        assert_eq!(
            parse_downloads(html),
            [DownloadOption { label: "4K · 11.1 MB".into(), url: "https://motionbgs.com/dl/4k/5296".into() }]
        );
    }
}
