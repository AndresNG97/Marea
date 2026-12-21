//! Checks that the online sources still answer as expected: `cargo run -p marea_sources --example online`
use marea_core::ports::{Catalog, CatalogFilter};
use marea_sources::{motion_backgrounds::MotionBackgrounds, remote_image, workshop};

fn main() -> anyhow::Result<()> {
    let site = MotionBackgrounds;
    for filter in [CatalogFilter::Latest, CatalogFilter::Topic("rain".into()), CatalogFilter::Text("sunset".into())] {
        let first = site.search(&filter, None)?;
        println!("{filter:?}: {} items, next {:?}, first {:?}", first.items.len(), first.next, first.items.first().map(|i| &i.title));
        if let Some(next) = &first.next {
            println!("  page 2: {} items", site.search(&filter, Some(next))?.items.len());
        }
        if let Some(item) = first.items.first() {
            println!("  {:?}; preview {} bytes", site.downloads(item)?, remote_image::fetch(&item.preview_url)?.len());
        }
    }
    for text in ["", "rainy street"] {
        let page = workshop::search(text, None)?;
        println!("workshop {text:?}: {} items, first {:?}", page.items.len(), page.items.first());
        println!("  page 2: {} items; preview {} bytes", workshop::search(text, Some("2"))?.items.len(), remote_image::fetch(&page.items[0].preview_url)?.len());
    }
    Ok(())
}
