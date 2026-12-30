//! The reading view, notes and "Download with Prism" as the window sees them. What an article is
//! made of is decided in `reader.rs`, and the talk with Prism is in `prism.rs`.

use std::collections::HashMap;
use std::path::PathBuf;

use serde_json::json;

use super::{Browser, PendingDownloadRequest, ScriptKind, UserEvent, is_web, maybe_shrink_map};
use crate::adblock::ResourceType;
use crate::config::ReaderView;
use crate::ipc::{Capability, ReaderAction};
use crate::protocol::{self, InternalPage};
use crate::reader::{self, Article};
use crate::tabs::{Placement, TabId};
use crate::webview::ViewKind;
use crate::{downloader, downloads, platform, prism};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Purpose {
    Read,
    Note,
}

struct Opened {
    article: Article,
    /// The note made of it.
    saved: Option<PathBuf>,
}

#[derive(Default)]
pub(super) struct Reader {
    /// Pages asked for their article, with the address they had then.
    asked: HashMap<TabId, (String, Purpose)>,
    /// Text only, kept until the tab closes: Back and Forward need it. Never written to disk.
    articles: HashMap<TabId, Opened>,
}

impl Reader {
    pub(super) fn forget(&mut self, tab: TabId) {
        self.asked.remove(&tab);
        self.articles.remove(&tab);
        maybe_shrink_map(&mut self.articles);
    }
}

/// Address of the reading view of `url`.
fn reader_address(url: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(url.as_bytes()).collect();
    format!("{}?url={encoded}", InternalPage::Reader.display_url())
}

/// The page behind a reading view.
fn source_of(tab_url: &str) -> Option<String> {
    if protocol::page_of(tab_url) != Some(InternalPage::Reader) {
        return None;
    }
    let (_, query) = tab_url.split_once('?')?;
    let found = url::form_urlencoded::parse(query.as_bytes()).find(|(name, _)| name == "url")?.1.into_owned();
    is_web(&found).then_some(found)
}

impl Browser {
    /// A short text in the address bar.
    pub(super) fn notice(&self, key: &str, vars: &serde_json::Value) {
        self.views.eval_chrome(&format!("window.mb && window.mb.notice && window.mb.notice({}, {vars});", json!(key)));
    }

    /// Open the reading view of the active tab, or go back to its page.
    pub(super) fn toggle_reader(&mut self) {
        let Some(tab) = self.tabs.active() else { return };
        let (id, source) = (tab.id, source_of(&tab.url));
        match source {
            Some(url) => self.leave_reader(id, &url),
            None => self.ask_article(id, Purpose::Read),
        }
    }

    fn leave_reader(&mut self, id: TabId, url: &str) {
        let behind = self.tabs.get(id).and_then(|t| t.back_stack.last()).is_some_and(|back| back == url);
        if behind && self.tabs.active_id() == Some(id) {
            self.go_back();
        } else {
            self.load_in_tab(Some(id), url);
        }
    }

    pub(super) fn ask_article(&mut self, id: TabId, purpose: Purpose) {
        let Some(url) = self.tabs.get(id).map(|t| t.url.clone()) else { return };
        let is_page = is_web(&url) && self.views.kind(id) == Some(ViewKind::Web) && !self.tab_errors.contains_key(&id);
        if is_page && self.views.eval_tab_with_result(id, &reader::extract_script(), ScriptKind::Article) {
            self.reader.asked.insert(id, (url, purpose));
        } else if is_page || self.tab_errors.contains_key(&id) {
            self.notice("chrome.noArticle", &json!({}));
        }
    }

    pub(super) fn on_article(&mut self, id: TabId, answer: &str) {
        let Some((url, purpose)) = self.reader.asked.remove(&id) else { return };
        let Some(tab) = self.tabs.get(id).filter(|t| t.url == url) else { return };
        let blocker = &self.adblock;
        let paused = blocker.is_inactive_on(&url);
        let keep = |picture: &str| paused || !blocker.check(picture, &url, ResourceType::Image);
        let answer = reader::parse(answer, &url, &tab.title, &keep);
        let Some(article) = answer.article else {
            self.notice("chrome.noArticle", &json!({}));
            return;
        };
        if purpose == Purpose::Note {
            match self.write_note(&article) {
                Ok(path) => self.notice("chrome.noteSaved", &json!({ "folder": folder_name(&path) })),
                Err(e) => {
                    tracing::warn!("note not saved: {e}");
                    self.notice("chrome.noteFailed", &json!({}));
                }
            }
            return;
        }
        let address = reader_address(&url);
        let opened = Opened { article, saved: None };
        if answer.unsaved {
            // Leaving the page would lose what the person wrote there.
            let new = self.open_tab(&address, Placement::After(id));
            self.reader.articles.insert(new, opened);
            self.notice("chrome.readerNewTab", &json!({}));
        } else {
            // The page's own view ends here, and its memory comes back.
            self.reader.articles.insert(id, opened);
            self.load_in_tab(Some(id), &address);
        }
    }

    fn write_note(&self, article: &Article) -> std::io::Result<PathBuf> {
        let dir = reader::notes_dir(&self.config.reader.notes_folder);
        let text = article.markdown(&reader::today());
        downloads::save_new(&dir, &article.file_name(), text.as_bytes(), false)
    }

    pub(super) fn reader_state(&self, tab: TabId, appearance: &serde_json::Value) -> serde_json::Value {
        let source = self.tabs.get(tab).and_then(|t| source_of(&t.url)).unwrap_or_default();
        let opened = self.reader.articles.get(&tab).filter(|o| o.article.url == source);
        json!({
            "type": "state",
            "appearance": appearance,
            "view": self.config.reader.view,
            "source": source,
            "article": opened.map(|o| o.article.json()),
            "saved": opened.and_then(|o| o.saved.as_deref()).map(folder_name),
        })
    }

    pub(super) fn reader_action(&mut self, id: TabId, action: ReaderAction) {
        let Some(source) = self.tabs.get(id).and_then(|t| source_of(&t.url)) else { return };
        match action {
            ReaderAction::Leave => self.leave_reader(id, &source),
            ReaderAction::Save => {
                let Some(opened) = self.reader.articles.get(&id).filter(|o| o.article.url == source) else { return };
                // A second click doesn't make a second note.
                let result = match opened.saved.clone().filter(|path| path.is_file()) {
                    Some(path) => Ok(path),
                    None => self.write_note(&opened.article),
                };
                let answer = match &result {
                    Ok(path) => json!({ "type": "noteSaved", "folder": folder_name(path) }),
                    Err(e) => {
                        tracing::warn!("note not saved: {e}");
                        json!({ "type": "noteFailed" })
                    }
                };
                if let Some(opened) = self.reader.articles.get_mut(&id) {
                    opened.saved = result.ok();
                }
                self.send_to_page(id, Capability::Reader, &answer);
            }
            ReaderAction::ShowNote => {
                if let Some(path) = self.reader.articles.get(&id).and_then(|o| o.saved.as_deref()).filter(|p| p.is_file()) {
                    platform::reveal_path(path);
                }
            }
        }
    }

    pub(super) fn set_reader_view(&mut self, view: ReaderView) {
        let mut next = self.config.clone();
        next.reader.view = view;
        self.apply_config(next);
    }

    pub(super) fn pick_notes_folder(&mut self, tab: TabId, cap: Capability) {
        let initial = reader::notes_dir(&self.config.reader.notes_folder);
        let initial = initial.ancestors().find(|dir| dir.is_dir());
        if let Some(dir) = self.views.pick_folder(initial) {
            let mut next = self.config.clone();
            next.reader.notes_folder = dir.display().to_string();
            self.apply_config(next);
            self.send_page_state(tab, cap);
        }
    }

    /// Prism may get downloads of this window: it is installed and the window is not private.
    pub(super) fn prism(&self) -> Option<prism::Host> {
        if self.is_private() { None } else { prism::find() }
    }

    /// "Download with Prism" in the page menu.
    pub(super) fn download_with_prism(&mut self, url: String) {
        let page = self.tabs.active().map(|t| t.url.clone()).filter(|u| is_web(u));
        let request = PendingDownloadRequest { url, referer: page, ..PendingDownloadRequest::default() };
        if !self.send_to_prism(request, true) {
            self.notice("chrome.prismFailed", &json!({}));
        }
    }

    /// Hand `request` to Prism, on a thread of its own. False: Prism can't get it.
    pub(super) fn send_to_prism(&mut self, request: PendingDownloadRequest, chosen: bool) -> bool {
        let Some(host) = self.prism().filter(|_| is_web(&request.url)) else { return false };
        let job = prism::Job {
            url: request.url.clone(),
            // Prism passes it on to the site of the file.
            page: request.referer.as_deref().and_then(|p| crate::privacy::referrer_for_navigation(p, &request.url, true)),
            file_name: (!request.suggested_name.is_empty())
                .then(|| downloads::sanitize_file_name(&request.suggested_name)),
            size: request.total_bytes,
            user_agent: request.user_agent.clone().unwrap_or_else(downloader::default_user_agent),
            chosen,
        };
        let (proxy, window) = (self.proxy.clone(), self.window_id());
        let started = std::thread::Builder::new().name("prism".into()).spawn(move || {
            let sent = prism::send(&host, &job).inspect_err(|e| tracing::warn!("Prism: {e}")).is_ok();
            let fallback = (!chosen).then_some(request);
            let _ = proxy.send_event(UserEvent::PrismAnswered { window, sent, fallback });
        });
        started.is_ok()
    }

    /// `fallback`: a download that went to Prism by itself, and is ours when Prism didn't take it.
    pub(super) fn on_prism_answered(&mut self, sent: bool, fallback: Option<PendingDownloadRequest>) {
        match (sent, fallback) {
            (true, _) => self.notice("chrome.prismSent", &json!({})),
            (false, None) => self.notice("chrome.prismFailed", &json!({})),
            (false, Some(request)) => {
                self.notice("chrome.prismFallback", &json!({}));
                self.download_here(request);
            }
        }
    }
}

/// The last part of the folder of a file, which people know.
fn folder_name(path: impl AsRef<std::path::Path>) -> String {
    let folder = path.as_ref().parent().and_then(|p| p.file_name());
    folder.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_of_a_reading_view_names_one_web_page() {
        let page = "https://a.test/x?y=1&url=https://b.test/#part";
        assert_eq!(source_of(&reader_address(page)).as_deref(), Some(page));
        assert_eq!(source_of(&reader_address("file:///c:/x")), None);
        assert_eq!(source_of(&reader_address("javascript:alert(1)")), None);
        assert_eq!(source_of(&InternalPage::Reader.display_url()), None);
        assert_eq!(source_of("https://a.test/?url=https://b.test/"), None);
    }
}
