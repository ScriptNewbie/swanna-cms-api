use std::sync::LazyLock;

use laravel::prelude::*;
use laravel::view::View;
use pulldown_cmark::{Parser, html};
use regex::{Captures, Regex};
use serde::Serialize;

use crate::models::News;

/// A plain HTML page with the latest news, for browsers too old for the main website.
pub async fn index() -> laravel::Result<View> {
    let news = News::query().order_by(News::id.desc()).limit(10).get().await?;

    let news_items: Vec<LegacyNews> = news
        .iter()
        .map(|news| LegacyNews {
            title: news.title.clone(),
            date: news.display_date(),
            content: markdown_to_html(&rewrite_links(&news.content)),
        })
        .collect();

    Ok(view("legacy", data! { news_items }))
}

#[derive(Serialize)]
struct LegacyNews {
    title: String,
    date: String,
    content: String,
}

static RELATIVE_LINK: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(.*?)\]\((/.*?)\)").expect("valid regex"));

/// Points PDF links at the API and turns other site-relative links into the old site's hash
/// routes (`/kontakt` becomes `#kontakt`), as the PHP app did.
fn rewrite_links(content: &str) -> String {
    let content = content.replace("/pdf", "https://api.swanna.net.pl/api/files");

    RELATIVE_LINK
        .replace_all(&content, |captures: &Captures| {
            format!("[{}]({})", &captures[1], captures[2].replace('/', "#"))
        })
        .into_owned()
}

fn markdown_to_html(markdown: &str) -> String {
    let mut output = String::new();

    html::push_html(&mut output, Parser::new(markdown));

    output
}
