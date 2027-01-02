//! The top bar state snapshot (`window.mb.update(...)`), pushed at most once
//! per event-loop iteration.

use serde::Serialize;

use super::{Browser, is_new_tab, is_web, search_engine_display_name};
use crate::branding;
use crate::characters::{Character, Colors, Part};
use crate::config::{NewTabPrefs, NtpScene, QuickLink, Theme};
use crate::energy::PowerStatus;
use crate::looks::{self, Look};
use crate::navigation::{self, SearchEngine, Security};
use crate::protocol;
use crate::storage::{Bookmark, DownloadState};
use crate::tabs::{SplitView, TabGroup, TabGroupId, TabId, TabState, cut};
use crate::zoom;

/// Bookmarks shown on the bookmarks bar (the rest are on the Bookmarks page).
const BAR_ITEMS: usize = 40;
/// The tab strip only needs the site of each address (bytes).
const TAB_URL_LIMIT: usize = 2048;
/// Bookmarks around the girl of the New Tab page.
const RING_ITEMS: usize = 8;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TabInfo<'a> {
    id: TabId,
    title: &'a str,
    url: &'a str,
    pinned: bool,
    state: TabState,
    loading: bool,
    favicon: Option<String>,
    audio: bool,
    muted: bool,
    group_id: Option<TabGroupId>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct NewTabInfo<'a> {
    quick_links: Vec<LinkInfo<'a>>,
    /// The first bookmarks, only while the page shows them around the girl.
    bookmarks: Vec<BarItem<'a>>,
    looks: Vec<LookInfo<'a>>,
    /// What the update button says. None where nothing updates itself.
    updates: Option<serde_json::Value>,
    is_private: bool,
    prefs: &'a NewTabPrefs,
    wallpaper_url: Option<String>,
    notes: &'a str,
}

/// A Quick Link with its site icon, if one is cached.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LinkInfo<'a> {
    title: &'a str,
    url: &'a str,
    favicon: Option<String>,
}

/// One of the person's own pictures.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct LookInfo<'a> {
    id: String,
    url: String,
    #[serde(flatten)]
    look: &'a Look,
    /// Only for a downloaded character: her background and the colours of the page.
    tiles: Option<Tiles>,
    colors: Option<&'a Colors>,
}

#[derive(Serialize)]
struct Tiles {
    day: String,
    night: String,
}

impl<'a> LookInfo<'a> {
    fn downloaded(id: String, c: &'a Character) -> Self {
        let url = |part| protocol::character_url(&c.id, c.version, part);
        let tiles = Tiles { day: url(Part::Day), night: url(Part::Night) };
        Self { id, url: url(Part::Picture), look: &c.look, tiles: Some(tiles), colors: Some(&c.colors) }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ShieldInfo {
    active: bool,
    blocked: u32,
    blocked_network: u32,
    blocked_cosmetic: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DownloadsInfo {
    /// Show the downloads button (this session has downloads).
    visible: bool,
    active: usize,
    /// Overall progress 0..1 of running downloads with a known size.
    progress: Option<f64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BarItem<'a> {
    title: &'a str,
    url: &'a str,
    favicon: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UpdatePill<'a> {
    version: &'a str,
    display_version: String,
    /// An automatic update is ready and offers to restart.
    ready: bool,
    /// Until it does so by itself.
    seconds: Option<u64>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ChromeState<'a> {
    tabs: Vec<TabInfo<'a>>,
    active_id: Option<TabId>,
    url: &'a str,
    /// What was left half-written in the active tab.
    omnibox_draft: Option<&'a str>,
    /// The search engine in use and its name, for the button in the search bars.
    engine: SearchEngine,
    engine_name: String,
    search_draft: Option<&'a str>,
    security: Security,
    loading: bool,
    can_go_back: bool,
    can_go_forward: bool,
    can_reopen: bool,
    sleeping_count: usize,
    memory_saver: bool,
    fullscreen: bool,
    maximized: bool,
    custom_window_controls: bool,
    macos_traffic_lights_pad: u32,
    is_private: bool,
    chrome_height: u32,
    sidebar_width: u32,
    appearance: serde_json::Value,
    resolved_theme: Theme,
    groups: &'a [TabGroup],
    pinned_tab_groups: Vec<&'a TabGroup>,
    split: Option<SplitView>,
    energy_saver_active: bool,
    power_status: PowerStatus,
    /// Present while the active tab shows the New Tab page.
    new_tab: Option<NewTabInfo<'a>>,
    /// Zoom percentage when it is not 100%.
    zoom: Option<u32>,
    bookmarkable: bool,
    bookmarked: bool,
    has_saved_passwords: bool,
    /// The site of the window that the page wanted and nobody had asked for.
    blocked_popup: Option<String>,
    /// Whether the tab shows a reading view; nothing where there is no page to read.
    reader: Option<bool>,
    shield: Option<ShieldInfo>,
    /// Companies that follow the person are blocked here.
    trackers: bool,
    downloads: DownloadsInfo,
    active_panel: Option<&'static str>,
    bookmarks_bar: Vec<BarItem<'a>>,
    update: Option<UpdatePill<'a>>,
}

impl Browser {
    fn link_info<'a>(&self, link: &'a QuickLink) -> LinkInfo<'a> {
        let favicon = crate::favicons::default_quicklink_icon(&link.url)
            .map(str::to_string)
            .or_else(|| {
                crate::favicons::lookup_favicon_key(&self.favicon_keys, &link.url).map(protocol::favicon_url)
            });
        LinkInfo { title: &link.title, url: &link.url, favicon }
    }

    fn bar_item<'a>(&self, b: &'a Bookmark) -> BarItem<'a> {
        BarItem {
            title: &b.title,
            url: &b.url,
            favicon: crate::favicons::origin_of(&b.url)
                .and_then(|o| self.favicon_keys.get(&o))
                .or(b.favicon.as_ref())
                .map(|k| protocol::favicon_url(k)),
        }
    }

    /// The characters to choose from, in the order in which they joined the project.
    pub(super) fn look_infos(&self) -> Vec<LookInfo<'_>> {
        // A newer version of one that came with the program stands in its place.
        let built_in = self.looks.iter().map(|(slot, look)| {
            let id = format!("own{slot}");
            let info = match looks::id_of(*slot).and_then(|name| self.characters.get(name)) {
                Some(newer) => LookInfo::downloaded(id, newer),
                None => LookInfo { id, url: protocol::look_url(*slot), look, tiles: None, colors: None },
            };
            (looks::place_of(*slot), info)
        });
        let others = self.characters.installed.iter().filter(|c| looks::slot_of(&c.id).is_none());
        let others = others.map(|c| (c.place, LookInfo::downloaded(format!("pack:{}", c.id), c)));
        let mut all: Vec<_> = built_in.chain(others).collect();
        all.sort_by_key(|(place, _)| *place);
        all.into_iter().map(|(_, info)| info).collect()
    }

    /// Push the top bar state if anything changed since the last push.
    pub fn flush(&mut self) {
        if self.downloads_dirty {
            self.flush_downloads();
        }
        if self.overlay.refresh_pending {
            self.refresh_panel();
        }
        if !(self.chrome_dirty && self.chrome_ready) {
            return;
        }
        self.chrome_dirty = false;
        let json = {
            let state = self.chrome_state();
            serde_json::to_string(&state)
        };
        match json {
            Ok(json) => self.views.eval_chrome(&format!("window.mb && window.mb.update({json});")),
            Err(e) => tracing::error!("could not serialise top bar state: {e}"),
        }
    }

    fn chrome_state(&self) -> ChromeState<'_> {
        let active = self.tabs.active();
        let url = active.map_or("", |t| t.url.as_str());
        let web = is_web(url);
        let has_view = active.is_some_and(|t| self.views.has_view(t.id));
        let is_private = self.is_private();
        let downloads = {
            let model = self.downloads.borrow();
            let running: Vec<_> = model.items().iter().filter(|d| d.state == DownloadState::InProgress).collect();
            let (got, total) = running
                .iter()
                .filter_map(|d| d.total.map(|t| (d.received, t)))
                .fold((0u64, 0u64), |(g, t), (r, n)| (g + r.min(n), t + n));
            DownloadsInfo {
                visible: true,
                active: running.len(),
                progress: (total > 0).then_some(got as f64 / total as f64),
            }
        };
        let active_panel = match self.overlay.panel {
            Some(super::overlay::PanelKind::Downloads) => Some("downloads"),
            Some(super::overlay::PanelKind::Shield) => Some("shield"),
            Some(super::overlay::PanelKind::Trackers) => Some("trackers"),
            Some(super::overlay::PanelKind::TabSearch) => Some("tabSearch"),
            Some(super::overlay::PanelKind::Bookmark) => Some("bookmark"),
            Some(super::overlay::PanelKind::HoverCard) => Some("hoverCard"),
            Some(super::overlay::PanelKind::Find) => Some("find"),
            Some(super::overlay::PanelKind::Suggestions) => Some("suggestions"),
            Some(super::overlay::PanelKind::ContextMenu) => Some("contextMenu"),
            Some(super::overlay::PanelKind::PasswordPrompt) => Some("passwordPrompt"),
            Some(super::overlay::PanelKind::PasswordAutofill) => Some("passwordAutofill"),
            None => None,
        };
        let on_new_tab = is_new_tab(url);
        let bar = if self.config.appearance.bookmarks_bar_visible(on_new_tab) && !is_private {
            self.bookmarks.iter().take(BAR_ITEMS).map(|b| self.bar_item(b)).collect()
        } else {
            Vec::new()
        };
        let wallpaper_url = (on_new_tab && !is_private && self.config.new_tab.has_wallpaper)
            .then(|| protocol::wallpaper_url(self.wallpaper_version));
        let update = if is_private {
            None
        } else {
            let notice = self.update_notice();
            self.visible_update()
                .map(|info| UpdatePill {
                    ready: notice.is_some(),
                    seconds: notice.flatten(),
                    version: &info.version,
                    display_version: branding::format_display_version(&info.version),
                })
        };
        let pinned_tab_groups = if self.config.appearance.show_tab_groups_in_bookmarks && !is_private {
            self.tabs.groups().iter().filter(|g| g.pinned_to_bookmarks).collect()
        } else {
            Vec::new()
        };
        ChromeState {
            tabs: self
                .tabs
                .tabs()
                .iter()
                .map(|t| TabInfo {
                    id: t.id,
                    title: &t.title,
                    url: cut(&t.url, TAB_URL_LIMIT),
                    pinned: t.pinned,
                    state: t.state,
                    loading: t.loading,
                    favicon: t.favicon.as_deref().map(protocol::favicon_url),
                    audio: t.playing_audio,
                    muted: t.muted,
                    group_id: t.group_id,
                })
                .collect(),
            active_id: self.tabs.active_id(),
            url: cut(url, navigation::SHOWN_URL_LIMIT),
            omnibox_draft: active.and_then(|t| t.omnibox_draft.as_deref()),
            engine: self.config.search.engine,
            engine_name: search_engine_display_name(self.config.search.engine, &self.config.language),
            search_draft: active.and_then(|t| t.search_draft.as_deref()),
            security: match self.tabs.active_id() {
                // Nothing was loaded from the address, so there is no secure connection.
                Some(id) if self.tab_errors.contains_key(&id) => Security::Insecure,
                _ => navigation::security_of(url),
            },
            loading: active.is_some_and(|t| t.loading),
            can_go_back: active.is_some_and(|t| t.can_go_back || !t.back_stack.is_empty()),
            can_go_forward: active.is_some_and(|t| t.can_go_forward || !t.forward_stack.is_empty()),
            can_reopen: self.tabs.closed_count() > 0,
            sleeping_count: self.tabs.sleeping_count(),
            memory_saver: self.config.performance.sleep_policy().enabled,
            fullscreen: self.fullscreen,
            maximized: self.maximized,
            custom_window_controls: crate::platform::CUSTOM_WINDOW_CONTROLS,
            macos_traffic_lights_pad: crate::platform::MACOS_TRAFFIC_LIGHTS_PAD,
            is_private,
            chrome_height: self.config.appearance.chrome_height_for(on_new_tab),
            sidebar_width: self.config.appearance.sidebar_width_px(),
            appearance: self.appearance_payload(),
            resolved_theme: self.resolved_theme(),
            groups: self.tabs.groups(),
            pinned_tab_groups,
            split: self.tabs.split_view(),
            energy_saver_active: self.energy_saver_active(),
            power_status: self.power_status,
            new_tab: on_new_tab.then(|| NewTabInfo {
                quick_links: if is_private {
                    Vec::new()
                } else {
                    self.config.quick_links.iter().map(|l| self.link_info(l)).collect()
                },
                bookmarks: if is_private || self.config.new_tab.scene == NtpScene::None {
                    Vec::new()
                } else {
                    self.bookmarks.iter().take(RING_ITEMS).map(|b| self.bar_item(b)).collect()
                },
                looks: self.look_infos(),
                updates: (crate::branding::SELF_UPDATES && !is_private).then(|| self.button_status()),
                is_private,
                prefs: &self.config.new_tab,
                wallpaper_url,
                notes: if is_private { "" } else { &self.notes_text },
            }),
            zoom: active.filter(|t| has_view && !zoom::is_default(t.zoom)).map(|t| zoom::percent(t.zoom)),
            bookmarkable: web && !is_private,
            bookmarked: web && !is_private && self.bookmark_urls.contains(url),
            has_saved_passwords: web && !is_private && active.is_some_and(|t| self.tab_has_saved_passwords.contains(&t.id)),
            blocked_popup: active
                .filter(|_| web && has_view)
                .and_then(|t| self.blocked_popups.get(&t.id))
                .and_then(|url| crate::navigation::host_of(url)),
            reader: match crate::protocol::page_of(url) {
                Some(crate::protocol::InternalPage::Reader) => Some(true),
                _ => (web && has_view).then_some(false),
            },
            shield: crate::platform::CONTENT_BLOCKING.then(|| ShieldInfo {
                // Without a website it shows the switch for all of them.
                active: if web { !self.adblock.is_inactive_on(url) } else { self.config.adblock.enabled },
                blocked: active.map_or(0, |t| t.blocked),
                blocked_network: active.map_or(0, |t| {
                    self.blocked_network_by_tab.get(&t.id).copied().unwrap_or(t.blocked)
                }),
                blocked_cosmetic: active.map_or(0, |t| self.blocked_cosmetic_by_tab.get(&t.id).copied().unwrap_or(0)),
            }),
            trackers: self.blocks_followers_on(if web { url } else { "" }),
            downloads,
            active_panel,
            bookmarks_bar: bar,
            update,
        }
    }
}
