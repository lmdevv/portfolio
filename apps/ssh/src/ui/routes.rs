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
    pub(crate) fn section(&self) -> usize {
        match self {
            Self::Home => 0,
            Self::Projects => 1,
            Self::Experience => 2,
            Self::Blog(_) | Self::Article(_) => 3,
            Self::About => 4,
            Self::Contact => 5,
            Self::Missing(_) => 0,
        }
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
    let p = path.trim().trim_matches('/');
    match p {
        "" | "home" => Route::Home,
        "projects" => Route::Projects,
        "experience" => Route::Experience,
        "blog" => Route::Blog(None),
        "about" => Route::About,
        "contact" => Route::Contact,
        _ => {
            if let Some(cat) = p.strip_prefix("blog/category/")
                && let Some(category) = items(&a["articles"])
                    .iter()
                    .map(|v| text_field(v, "category"))
                    .find(|c| c.to_lowercase().replace(' ', "-") == cat)
            {
                return Route::Blog(Some(category.into()));
            }
            let slug = p.strip_prefix("blog/").unwrap_or(p);
            items(&a["articles"])
                .iter()
                .position(|v| text_field(v, "slug") == slug)
                .map(Route::Article)
                .unwrap_or(Route::Missing(format!("/{p}")))
        }
    }
}
