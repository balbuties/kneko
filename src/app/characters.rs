//! The list of characters in the Customize drawer of the New Tab page: what there is, what is on this
//! computer, and the clicks on it. The network and the files are in `characters.rs`.

use std::collections::HashSet;

use serde_json::json;

use super::{Browser, UserEvent};
use crate::characters::{self, Character, Listed, Problem};
use crate::config::NtpScene;
use crate::looks;

#[derive(Debug, Default)]
pub(super) struct Characters {
    pub(super) installed: Vec<Character>,
    /// From the repository, since the list was last opened.
    listed: Vec<Listed>,
    loading: bool,
    problem: Option<Problem>,
    /// Being downloaded now.
    busy: HashSet<String>,
    failed: HashSet<String>,
}

impl Characters {
    pub(super) fn new(installed: Vec<Character>) -> Self {
        Self { installed, ..Self::default() }
    }

    pub(super) fn get(&self, id: &str) -> Option<&Character> {
        self.installed.iter().find(|c| c.id == id)
    }

    /// Every line of the drawer: the list, then those on this computer that are no longer in it.
    fn lines(&self) -> Vec<serde_json::Value> {
        let line = |id: &str, name: &str, listed: Option<&Listed>| {
            let mine = self.get(id).map(|c| c.version);
            let built_in = looks::slot_of(id);
            let have = mine.or(built_in.map(|_| looks::BUILT_IN_VERSION));
            let status = match (have, listed) {
                (Some(have), Some(listed)) if listed.version > have => "update",
                (Some(_), _) if mine.is_some() => "installed",
                (Some(_), _) => "included",
                (None, _) => "new",
            };
            json!({
                "id": id,
                "name": name,
                "size": listed.map(|l| l.size),
                "preview": listed.map(|l| &l.preview),
                "status": status,
                // One that came with the program returns when the download is removed.
                "removable": mine.is_some(),
                "scene": built_in.map_or_else(|| format!("pack:{id}"), |slot| format!("own{slot}")),
                "busy": self.busy.contains(id),
                "failed": self.failed.contains(id),
            })
        };
        let gone = self.installed.iter().filter(|c| !self.listed.iter().any(|l| l.id == c.id));
        self.listed
            .iter()
            .map(|l| line(&l.id, &l.name, Some(l)))
            .chain(gone.map(|c| line(&c.id, &c.look.name, None)))
            .collect()
    }
}

impl Browser {
    fn send_characters(&self) {
        let c = &self.characters;
        let message = json!({
            "loading": c.loading,
            "errorKey": c.problem.map(Problem::i18n_key),
            "items": c.lines(),
        });
        self.views.eval_chrome(&format!("window.mbNtp && window.mbNtp.characters({message});"));
    }

    /// The person opened the list: only now is the repository asked.
    pub(super) fn list_characters(&mut self) {
        if self.is_private() {
            return;
        }
        if !self.characters.loading {
            self.characters.loading = true;
            self.characters.problem = None;
            self.characters.failed.clear();
            let (proxy, window) = (self.proxy.clone(), self.views.window_id());
            std::thread::spawn(move || {
                let result = characters::fetch_list(&characters::source());
                let _ = proxy.send_event(UserEvent::CharactersListed { window, result });
            });
        }
        self.send_characters();
    }

    pub(super) fn on_characters_listed(&mut self, result: Result<Vec<Listed>, Problem>) {
        self.characters.loading = false;
        match result {
            Ok(listed) => self.characters.listed = listed,
            Err(problem) => self.characters.problem = Some(problem),
        }
        self.send_characters();
    }

    /// Download one of the list, or its newer version.
    pub(super) fn get_character(&mut self, id: &str) {
        let Some(listed) = self.characters.listed.iter().find(|l| l.id == id).cloned() else { return };
        if self.is_private() || !self.characters.busy.insert(id.to_string()) {
            return;
        }
        self.characters.failed.remove(id);
        let (proxy, window, dir) = (self.proxy.clone(), self.views.window_id(), self.paths.characters_dir());
        std::thread::spawn(move || {
            let ok = characters::install(&characters::source(), &listed, &dir).is_ok();
            let _ = proxy.send_event(UserEvent::CharacterSaved { window, id: listed.id, ok });
        });
        self.send_characters();
    }

    pub(super) fn on_character_saved(&mut self, id: &str, ok: bool) {
        self.characters.busy.remove(id);
        if ok {
            self.characters.installed = characters::installed(&self.paths.characters_dir());
            self.chrome_dirty = true;
        } else {
            self.characters.failed.insert(id.to_string());
        }
        self.send_characters();
    }

    pub(super) fn remove_character(&mut self, id: &str) {
        if self.is_private() || self.characters.busy.contains(id) || self.characters.get(id).is_none() {
            return;
        }
        let dir = self.paths.characters_dir();
        if let Err(e) = characters::remove(&dir, id) {
            tracing::warn!("could not remove the character {id}: {e}");
        }
        self.characters.installed = characters::installed(&dir);
        if self.config.new_tab.scene == NtpScene::Pack(id.to_string()) {
            let mut next = self.config.clone();
            next.new_tab.scene = NtpScene::Auto;
            self.apply_config(next);
        }
        self.chrome_dirty = true;
        self.send_characters();
    }

    /// Everything downloaded goes too when the browser starts over.
    pub(super) fn forget_characters(&mut self) {
        let _ = std::fs::remove_dir_all(self.paths.characters_dir());
        self.characters = Characters::default();
    }
}
