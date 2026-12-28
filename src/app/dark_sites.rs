//! Dark websites: while the browser is dark, the engine darkens the pages that stay white. Pages
//! that are dark by themselves are left as they are.

use super::*;

/// Hosts remembered as dark by themselves, so that their next page starts right.
const MAX_OWN_DARK: usize = 500;

impl Browser {
    /// Whether the engine should darken what this address shows, unless the page is dark by itself.
    fn may_darken(&self, url: &str) -> Option<String> {
        if !platform::CAN_DARKEN || !self.config.appearance.dark_sites || !self.views.is_dark() || !is_web(url) {
            return None;
        }
        AdBlocker::site_key(url).filter(|host| !self.config.privacy.exception_for(host).keep_light)
    }

    /// A page starts: go by what its site was the last time.
    pub(super) fn darken_page(&mut self, tab: TabId, url: &str) {
        let on = self.may_darken(url).is_some_and(|host| !self.own_dark.contains(&host));
        self.views.set_darkened(tab, on);
    }

    /// The page is there: ask it.
    pub(super) fn ask_own_dark(&self, tab: TabId) {
        if self.tabs.get(tab).is_some_and(|t| self.may_darken(&t.url).is_some()) {
            self.views.eval_tab_with_result(tab, page_scripts::OWN_DARK, ScriptKind::OwnDark);
        }
    }

    pub(super) fn on_own_dark(&mut self, tab: TabId, result: &str) {
        let own = match result {
            "true" => true,
            "false" => false,
            _ => return,
        };
        let Some(host) = self.tabs.get(tab).and_then(|t| self.may_darken(&t.url)) else { return };
        if own {
            if self.own_dark.len() >= MAX_OWN_DARK {
                self.own_dark.clear();
            }
            self.own_dark.insert(host);
        } else {
            self.own_dark.remove(&host);
        }
        self.views.set_darkened(tab, !own);
    }

    /// The theme or a choice changed: every open page follows without a reload.
    pub(super) fn refresh_dark_pages(&mut self) {
        let open: Vec<(TabId, String)> =
            self.tabs.tabs().iter().filter(|t| self.views.has_view(t.id)).map(|t| (t.id, t.url.clone())).collect();
        for (id, url) in open {
            self.darken_page(id, &url);
            self.ask_own_dark(id);
        }
    }

    /// For the shield panel: is this site darkened? `None` where there is nothing to choose.
    pub(super) fn dark_choice(&self, url: &str, host: &str) -> Option<bool> {
        if self.config.privacy.exception_for(host).keep_light {
            let dark = platform::CAN_DARKEN && self.config.appearance.dark_sites && self.views.is_dark();
            return (dark && is_web(url)).then_some(false);
        }
        self.may_darken(url).filter(|host| !self.own_dark.contains(host)).map(|_| true)
    }
}
