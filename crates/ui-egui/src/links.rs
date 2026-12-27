//! Support link: the Help menu, the About dialog, and the start screen open the user's email
//! app addressed to Patronus support.

use serde_json::{Value, json};

use crate::PatronusPhotoApp;

/// Patronus support email address.
pub const SUPPORT_EMAIL: &str = patronusphoto_engine::build_info::SUPPORT_EMAIL;
/// Mailto URI opened by Request Support.
pub const SUPPORT: &str = "mailto:support@patronusuk.com";

/// Help-menu link commands: (id, url). Labels live in `menus::UI_COMMANDS`.
pub const COMMANDS: &[(&str, &str)] = &[("help.requestSupport", SUPPORT)];

pub fn url_for(id: &str) -> Option<&'static str> {
    static URLS: std::sync::OnceLock<std::collections::HashMap<&'static str, &'static str>> = std::sync::OnceLock::new();
    URLS.get_or_init(|| {
        let mut urls = std::collections::HashMap::new();
        for &(id, url) in COMMANDS {
            urls.entry(id).or_insert(url);
        }
        urls
    })
    .get(id)
    .copied()
}

/// Open `url` in the system handler (browser for web URLs, email app for `mailto:`) and note it in
/// the status bar. Prefers the platform `open_url` service (reliable on Windows/macOS/Linux); falls
/// back to `ctx.open_url`.
pub fn open(app: &mut PatronusPhotoApp, ctx: &egui::Context, url: &str) -> Value {
    let opened = app.services.open_url.as_ref().map(|f| f(url).is_ok()).unwrap_or(false);
    if !opened {
        let open_url = if url.starts_with("mailto:") { egui::OpenUrl::same_tab(url) } else { egui::OpenUrl::new_tab(url) };
        ctx.open_url(open_url);
    }
    let template = "Opened {url}";
    app.ui.status = crate::i18n::fmt(tl!(template), &[("url", url)]);
    json!({"url": url})
}

/// Open a saved local file through the platform `open_url` service (no-op when unset, as on
/// the web), reporting a failure in the status bar without failing the save.
pub fn open_file(app: &mut PatronusPhotoApp, path: &str) {
    let Some(open_url) = app.services.open_url.as_ref() else { return };
    if let Err(e) = open_url(path) {
        app.ui.status = e;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_open_through_the_platform_service() {
        // Issue #14: links (Help menu, About dialog, start-page link) must route through the
        // `open_url` service rather than the unreliable `ctx.open_url`.
        use std::sync::{Arc, Mutex};
        let opened: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let rec = opened.clone();
        let services = crate::Services {
            open_url: Some(Box::new(move |u: &str| {
                rec.lock().unwrap().push(u.to_string());
                Ok(())
            })),
            ..Default::default()
        };
        let mut app = PatronusPhotoApp::new(patronusphoto_engine::Session::new(), services);
        let ctx = app.ctx().clone();
        // Every Help-menu link id reaches the service with its URL.
        for (id, url) in COMMANDS {
            crate::menus::invoke(&mut app, &ctx, id, json!({})).unwrap();
            assert_eq!(opened.lock().unwrap().last().map(String::as_str), Some(*url), "{id}");
        }
        // The direct open() helper (About dialog) also uses it.
        open(&mut app, &ctx, SUPPORT);
        assert_eq!(opened.lock().unwrap().last().map(String::as_str), Some(SUPPORT));

        // Help menu exposes Request Support and none of the removed GitHub/ArtCraft links.
        let rows = crate::menus::menu_rows(&app);
        let help_ids: Vec<&str> = rows.iter().filter(|r| r.path == ["Help"]).map(|r| r.command.id.as_str()).collect();
        assert!(help_ids.contains(&"help.requestSupport"), "Help menu includes Request Support: {help_ids:?}");
        for removed in ["help.discord", "help.website", "help.artcraftWebsite", "help.github", "help.reportIssue"] {
            assert!(!help_ids.contains(&removed), "Help menu should not include {removed}: {help_ids:?}");
        }

        // About dialog exposes a single Request Support link and no GitHub links.
        let about = crate::dialogs::credits::about_info(&app);
        let support = about.community.expect("About dialog has Request Support");
        assert_eq!(support.label.as_str(), "Request Support");
        assert_eq!(support.url, SUPPORT);
        assert!(about.links.is_empty(), "About dialog should not have extra GitHub links: {:?}", about.links);
    }
}
