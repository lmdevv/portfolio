use super::theme::*;
use serde_json::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    Home,
    Projects,
    Experience,
    Blog(Option<String>),
    About,
    Contact,
    Article(usize),
    Missing(String),
}
impl Route {
    pub(crate) fn section(&self) -> Option<usize> {
        Some(match self {
            Self::Home => 0,
            Self::Projects => 1,
            Self::Experience => 2,
            Self::Blog(_) | Self::Article(_) => 3,
            Self::About => 4,
            Self::Contact => 5,
            Self::Missing(_) => return None,
        })
    }
}
pub(crate) fn numbered(n: usize) -> Route {
    match n % 6 {
        0 => Route::Home,
        1 => Route::Projects,
        2 => Route::Experience,
        3 => Route::Blog(None),
        4 => Route::About,
        _ => Route::Contact,
    }
}
pub(crate) fn parse_route(path: &str, a: &Value) -> Route {
    let path = path.trim().trim_matches('/');
    let parts: Vec<_> = path.split('/').filter(|part| !part.is_empty()).collect();
    let missing = || Route::Missing(format!("/{path}"));
    let articles = items(&a["articles"]);
    let article = |slug: &str| {
        articles
            .iter()
            .position(|v| text_field(v, "slug") == slug)
            .map(Route::Article)
            .unwrap_or_else(missing)
    };
    match parts.as_slice() {
        [] | ["home", ..] => Route::Home,
        ["projects"] => Route::Projects,
        ["experience"] => Route::Experience,
        ["about"] => Route::About,
        ["contact"] => Route::Contact,
        ["projects" | "experience" | "about" | "contact", ..] => missing(),
        ["blog"] => Route::Blog(None),
        ["blog", "category", slug, ..] => articles
            .iter()
            .map(|v| text_field(v, "category"))
            .find(|c| c.to_lowercase().replace(' ', "-") == *slug)
            .map(|c| Route::Blog(Some(c.into())))
            .unwrap_or_else(missing),
        ["blog", rest @ ..] => article(&rest.join("/")),
        _ => article(path),
    }
}
