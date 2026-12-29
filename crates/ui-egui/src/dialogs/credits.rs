//! The About window's data. The framework's `AboutDialog` draws it as a single About page without
//! the Contributors or AI Models tabs.

use craft::ui::dialog::DialogId;
use craft::ui::patterns::form_dialogs::{AboutInfo, AboutLink, AboutPages, AboutTab, Credits, HostedAbout, HostedReport};

use crate::PatronusPhotoApp;

/// One contributor row as build.rs bakes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Contributor {
    /// The GitHub login.
    pub login: &'static str,
    /// The display name, present only with recorded consent.
    pub display_name: Option<&'static str>,
    /// The real name, present only with recorded consent.
    pub real_name: Option<&'static str>,
    /// Merged pull requests.
    pub prs: u64,
    /// Commits.
    pub commits: u64,
    /// Lines added.
    pub lines_added: u64,
    /// Lines deleted.
    pub lines_deleted: u64,
    /// Binary assets added.
    pub binary_added: u64,
    /// Binary assets deleted.
    pub binary_deleted: u64,
    /// ISO 8601 UTC; empty for someone credited only through a merged PR.
    pub first_commit: &'static str,
    /// ISO 8601 UTC of the last commit; empty like `first_commit`.
    pub last_commit: &'static str,
}

/// One AI model row as build.rs bakes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Model {
    /// The company that made the model.
    pub company: &'static str,
    /// The model's name.
    pub model: &'static str,
    /// The model's version.
    pub version: &'static str,
    /// Commits the model took part in.
    pub commits: u64,
    /// Lines added.
    pub lines_added: u64,
    /// Lines deleted.
    pub lines_deleted: u64,
}

include!(concat!(env!("OUT_DIR"), "/credits.rs"));

/// Empty credits: Patronus Photo's About dialog shows only the About page, without Contributors or AI Models.
pub fn credits() -> Credits {
    Credits::new(Vec::new(), Vec::new(), 0)
}

/// The About tab's contents: name, blurb, version and the support button.
pub fn about_info(_app: &PatronusPhotoApp) -> AboutInfo {
    about_info_for(crate::os_window::identity(), patronusphoto_engine::build_info::long_version(), patronusphoto_engine::build_info::git_sha())
}

fn about_info_for(identity: crate::os_window::LaunchIdentity, version: String, commit: Option<&str>) -> AboutInfo {
    let nightly = identity == crate::os_window::LaunchIdentity::NightlyV1;
    let version = if nightly { nightly_about_version(&version, commit) } else { version };
    AboutInfo::new(crate::os_window::name_for(identity), tl!("Patronus Photo — a native image editor written in Rust."), version)
        .community(AboutLink::new(tl!("Request Support"), crate::links::SUPPORT))
        .built_with("egui · wgpu · patronusphoto-engine")
}

fn nightly_about_version(version: &str, commit: Option<&str>) -> String {
    format!("{version}\nCommit: {}", commit.filter(|value| !value.is_empty()).unwrap_or("unavailable"))
}

/// Opens the About dialog as a single About page (without Contributors or AI Models tabs).
pub fn open_about(app: &mut PatronusPhotoApp, _tab: AboutTab) -> DialogId {
    let dialog = HostedAbout::new(about_info(app), credits()).pages(AboutPages::Single);
    app.framework.dialogs.open(dialog)
}

/// Opens Help › System Info: the version line as the summary, the platform and graphics facts as lines.
pub fn open_system_info(app: &mut PatronusPhotoApp) -> DialogId {
    let mut lines = crate::gpu_status::system_info_ui(app);
    let summary = if lines.is_empty() { String::new() } else { lines.remove(0) };
    app.framework.dialogs.open(HostedReport::new(tl!("System Info"), summary, lines))
}

/// The result pump (a `TAKERS` row): opens a link the About dialog took and copies System Info. Each call takes only
/// what the dialogs filed since the last call.
pub(crate) fn take(app: &mut PatronusPhotoApp, ctx: &egui::Context) {
    if let Some(url) = app.framework.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) {
        crate::links::open(app, ctx, &url);
    }
    // Issue reports take the English lines whatever the interface language, as the Copy button always has.
    if app.framework.dialogs.get_mut::<HostedReport>().and_then(HostedReport::take_copied).is_some() {
        ctx.copy_text(crate::gpu_status::system_info(app).join("\n"));
    }
}

#[cfg(test)]
mod nightly_about_tests {
    use super::*;
    use crate::os_window::LaunchIdentity;

    #[test]
    fn stable_about_preserves_its_name_version_and_support_link() {
        let info = about_info_for(LaunchIdentity::Stable, "0.26.0 (dev build)".into(), None);
        let expected = AboutInfo::new("Patronus Photo", "", "0.26.0 (dev build)".to_owned());
        assert_eq!(info.app_name, expected.app_name);
        assert_eq!(info.version, expected.version);
        let blurb = info.blurb.as_str().to_ascii_lowercase();
        assert!(!blurb.contains("open-source") && !blurb.contains("open source"), "About blurb must not mention open source: {blurb}");
        assert!(info.links.is_empty(), "About dialog should not include external links: {:?}", info.links);
        let support = info.community.expect("About dialog has Request Support");
        assert_eq!(support.label.as_str(), "Request Support");
        assert_eq!(support.url, crate::links::SUPPORT);
    }

    #[test]
    fn nightly_about_names_its_channel_and_keeps_support_link() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let version = "0.26.0-nightly.20261121.17.1.g0123456789ab";
        let info = about_info_for(LaunchIdentity::NightlyV1, version.into(), Some(commit));
        let expected = AboutInfo::new("Patronus Photo Nightly", "", nightly_about_version(version, Some(commit)));
        assert_eq!(info.app_name, expected.app_name);
        assert_eq!(info.version, expected.version);
        assert!(info.links.is_empty());
        assert_eq!(info.community.unwrap().url, crate::links::SUPPORT);
    }

    #[test]
    fn nightly_about_retains_the_full_tag_and_commit_without_inventing_missing_provenance() {
        let commit = "0123456789abcdef0123456789abcdef01234567";
        let version = "0.26.0-nightly.20261121.17.1.g0123456789ab";
        assert_eq!(nightly_about_version(version, Some(commit)), format!("{version}\nCommit: {commit}"));
        assert_eq!(nightly_about_version(version, None), format!("{version}\nCommit: unavailable"));
        assert_eq!(nightly_about_version(version, Some("")), format!("{version}\nCommit: unavailable"));
    }

    #[test]
    fn about_dialog_omits_ai_models_and_contributors() {
        use egui_kittest::kittest::Queryable;
        let data = credits();
        assert!(data.models.is_empty(), "AI model credits must be omitted");
        assert!(data.contributors.is_empty(), "Contributor credits must be omitted");

        let mut app = PatronusPhotoApp::new(patronusphoto_engine::Session::new(), Default::default());
        open_about(&mut app, AboutTab::Models);
        let mut h = crate::shortcut_dispatch::tests::app_harness(app);
        h.run_steps(4);
        assert!(h.query_all_by_label("Request Support").next().is_some(), "About page still shows Request Support");
        assert!(h.query_all_by_label("Models").next().is_none(), "Models tab must not be shown");
        assert!(h.query_all_by_label("AI Models").next().is_none(), "AI Models tab must not be shown");
        assert!(h.query_all_by_label("Contributors").next().is_none(), "Contributors tab must not be shown");
    }
}
