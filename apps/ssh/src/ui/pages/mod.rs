use crate::ui::theme::*;
use serde_json::Value;

mod about;
mod article;
mod blog;
mod contact;
mod experience;
mod home;
mod projects;

pub(crate) use about::about_page;
pub(crate) use article::article_page;
pub(crate) use blog::blog_page;
pub(crate) use contact::contact_page;
pub(crate) use experience::experience_page;
pub(crate) use home::hero;
pub(crate) use projects::project_page;

pub(crate) fn categories(a: &Value) -> Vec<String> {
    let mut out = vec![];
    for article in items(&a["articles"]) {
        let c = text_field(article, "category").to_owned();
        if !out.contains(&c) {
            out.push(c)
        }
    }
    out
}

pub(crate) fn contact_links(a: &Value) -> Vec<&Value> {
    std::iter::once(&a["contact"]["email"])
        .chain(items(&a["contact"]["socials"]))
        .collect()
}

pub(crate) fn article_meta(a: &Value, author: bool) -> String {
    format!(
        "{}{} · {} min read{}",
        if author {
            format!("{} · ", text_field(a, "author"))
        } else {
            String::new()
        },
        text_field(a, "pubDate"),
        a["readingDuration"].as_u64().unwrap_or(0),
        if a["draft"].as_bool().unwrap_or(false) {
            "  draft "
        } else {
            ""
        }
    )
}
