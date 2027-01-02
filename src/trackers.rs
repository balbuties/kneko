//! Trackers that the browser finds by itself, next to the public lists of the ad blocker.
//!
//! A company whose files are part of many websites can put a cookie with a number for each person
//! in them and read it everywhere. One that is seen doing so on [`SITES`] different websites is
//! blocked on all of them from then on.
//!
//! * What is learned stays in one file of the profile. Until a company is blocked, the file names
//!   the websites it was seen on, so it is emptied together with the history.
//! * Private windows start from nothing and write nothing.
//! * Pages, frames, styles, fonts, videos and what [`NEEDED`] lists are never blocked by this.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use serde::{Deserialize, Serialize};

use crate::adblock::{ResourceType, http_host_slice};
use crate::privacy::PrivacySettings;
use crate::public_suffix::registrable;

pub const TRACKERS_FILE: &str = "trackers.json";

/// On how many websites a company has to be seen.
pub const SITES: usize = 3;

/// Companies in each half of the file.
const MAX_ENTRIES: usize = 1000;

/// A tracker that no page asked for in this time is forgotten.
const KEPT_DAYS: u32 = 180;

/// Sign-in, payment, "I'm not a robot", maps, videos and files that websites don't work without.
/// They stay subject to the lists and to the engine's own rules about cookies. Sorted.
const NEEDED: &[&str] = &[
    "adyen.com", "akamaized.net", "apple.com", "arkoselabs.com", "auth0.com", "bing.com", "bootstrapcdn.com",
    "braintreegateway.com", "challenges.cloudflare.com", "cloudflare.com", "cookiebot.com", "cookielaw.org",
    "discord.com", "disqus.com", "duckduckgo.com", "fastly.net", "funcaptcha.com", "github.com",
    "githubusercontent.com", "google.com", "googleapis.com", "googleusercontent.com", "googlevideo.com",
    "gravatar.com", "gstatic.com", "hcaptcha.com", "here.com", "jquery.com", "jsdelivr.net", "klarna.com",
    "live.com", "mapbox.com", "media-amazon.com", "microsoft.com", "microsoftonline.com", "msauth.net", "okta.com",
    "onetrust.com", "openstreetmap.org", "paypal.com", "paypalobjects.com", "recaptcha.net", "shopify.com",
    "shopifycdn.com", "soundcloud.com", "spotify.com", "ssl-images-amazon.com", "stripe.com", "stripe.network",
    "ttvnw.net", "twitch.tv", "typekit.net", "unpkg.com", "vimeo.com", "vimeocdn.com", "wikimedia.org",
    "wikipedia.org", "wp.com", "yandex.com", "yandex.net", "yandex.ru", "yastatic.net", "youtube-nocookie.com",
    "youtube.com", "ytimg.com",
];

/// Cookies of the network in front of a website: they tell people from robots or keep a visit on
/// the same server, and say nothing about who somebody is.
const TECHNICAL: &[&str] = &[
    "__cf", "_cfuvid", "cf_", "awsalb", "arraffinity", "ak_bmsc", "bm_", "_abck", "datadome", "incap_", "visid_incap",
    "nlbi_", "bigip", "__utmz",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Suspect {
    sites: Vec<String>,
    day: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Trackers {
    /// Company -> the last day a page asked for it.
    blocked: BTreeMap<String, u32>,
    suspects: BTreeMap<String, Suspect>,
    #[serde(skip)]
    dirty: bool,
}

/// The company behind an address (`https://cdn.example.co.uk/x` -> `example.co.uk`). Addresses of
/// the local network have none.
fn company(url: &str) -> Option<String> {
    let host = http_host_slice(url)?.to_ascii_lowercase();
    registrable(&host).map(str::to_string)
}

/// `amazon.de` and `amazon.com` are one owner.
fn brand(company: &str) -> &str {
    company.split('.').next().unwrap_or(company)
}

fn is_needed(company: &str) -> bool {
    NEEDED.binary_search(&company).is_ok()
}

fn may_block(kind: ResourceType) -> bool {
    use ResourceType as R;
    matches!(kind, R::Script | R::Image | R::Xhr | R::Ping | R::WebSocket | R::Other)
}

/// Whether a cookie can hold a number that belongs to one person: long enough, and mixed.
fn identifies(name: &str, value: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    let value = value.trim();
    if value.len() < 10 || TECHNICAL.iter().any(|t| name.starts_with(t)) {
        return false;
    }
    let mut seen = [false; 128];
    for b in value.bytes().filter(u8::is_ascii_alphanumeric) {
        seen[usize::from(b)] = true;
    }
    let digits = seen[usize::from(b'0')..=usize::from(b'9')].iter().any(|s| *s);
    digits && seen.iter().filter(|s| **s).count() >= 7
}

/// `Cookie: a=1; b=2`
pub fn sent_identifies(header: &str) -> bool {
    header.split(';').filter_map(|pair| pair.split_once('=')).any(|(name, value)| identifies(name, value))
}

/// `Set-Cookie: a=1; Max-Age=...`. One that ends with the visit follows nobody.
pub fn set_identifies(header: &str) -> bool {
    let mut parts = header.split(';');
    let Some((name, value)) = parts.next().and_then(|pair| pair.split_once('=')) else { return false };
    let stays = parts.any(|part| {
        let (key, time) = part.trim().split_once('=').unwrap_or_default();
        key.eq_ignore_ascii_case("expires") || key.eq_ignore_ascii_case("max-age") && !time.starts_with(['0', '-'])
    });
    stays && identifies(name, value)
}

/// Drop the entries that were seen longest ago.
fn trim<T>(map: &mut BTreeMap<String, T>, day: impl Fn(&T) -> u32) {
    while map.len() > MAX_ENTRIES {
        let Some(oldest) = map.iter().min_by_key(|(_, entry)| day(entry)).map(|(name, _)| name.clone()) else { return };
        map.remove(&oldest);
    }
}

impl Trackers {
    pub fn load(path: &Path, today: u32) -> Self {
        let mut all: Self = crate::config::load_json_or_default(path);
        let recent = |day: u32| day <= today && today - day <= KEPT_DAYS;
        all.blocked.retain(|name, day| recent(*day) && !is_needed(name));
        all.suspects.retain(|name, s| recent(s.day) && s.sites.len() < SITES && !is_needed(name));
        trim(&mut all.blocked, |day| *day);
        trim(&mut all.suspects, |s| s.day);
        all
    }

    /// Whether something changed since the last call.
    pub fn take_dirty(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }

    /// The companies that are blocked, by name.
    pub fn names(&self) -> Vec<&str> {
        self.blocked.keys().map(String::as_str).collect()
    }

    pub fn forget(&mut self) {
        *self = Self { dirty: true, ..Self::default() };
    }

    /// The history was erased: no website may be named any more.
    pub fn forget_sites(&mut self) {
        self.dirty |= !self.suspects.is_empty();
        self.suspects.clear();
    }

    /// The company to block for this request.
    fn blocks(&mut self, url: &str, page: &str, kind: ResourceType, today: u32) -> Option<String> {
        if self.blocked.is_empty() || !may_block(kind) {
            return None;
        }
        let name = company(url)?;
        let day = self.blocked.get_mut(&name)?;
        if brand(&company(page)?) == brand(&name) {
            return None;
        }
        if *day != today {
            *day = today;
            self.dirty = true;
        }
        Some(name)
    }

    /// Whether the cookies of this request can still tell something new.
    fn wants(&self, url: &str, page: &str) -> bool {
        let (Some(name), Some(site)) = (company(url), company(page)) else { return false };
        brand(&name) != brand(&site)
            && !is_needed(&name)
            && !self.blocked.contains_key(&name)
            && self.suspects.get(&name).is_none_or(|s| !s.sites.iter().any(|seen| brand(seen) == brand(&site)))
    }

    /// The company of `url` recognised the person on `page`.
    fn recognised(&mut self, url: &str, page: &str, today: u32) {
        if !self.wants(url, page) {
            return;
        }
        let (Some(name), Some(site)) = (company(url), company(page)) else { return };
        let suspect = self.suspects.entry(name.clone()).or_default();
        suspect.sites.push(site);
        suspect.day = today;
        self.dirty = true;
        if suspect.sites.len() >= SITES {
            tracing::info!("{name} follows from site to site: blocked from now on");
            self.suspects.remove(&name);
            self.blocked.insert(name, today);
            trim(&mut self.blocked, |day| *day);
        }
        trim(&mut self.suspects, |s| s.day);
    }
}

pub fn day_of(unix: i64) -> u32 {
    u32::try_from(unix / 86_400).unwrap_or(0)
}

/// What the views of websites ask.
#[derive(Clone)]
pub struct TrackerGuard {
    trackers: Rc<RefCell<Trackers>>,
    privacy: Rc<RefCell<PrivacySettings>>,
    now: fn() -> i64,
}

impl TrackerGuard {
    pub fn new(trackers: Rc<RefCell<Trackers>>, privacy: Rc<RefCell<PrivacySettings>>, now: fn() -> i64) -> Self {
        Self { trackers, privacy, now }
    }

    fn is_on(&self, page: &str) -> bool {
        let privacy = self.privacy.borrow();
        privacy.block_followers
            && http_host_slice(page).is_some_and(|host| {
                !privacy.exception_for(host).allow_followers
            })
    }

    pub fn blocks(&self, url: &str, page: &str, kind: ResourceType) -> Option<String> {
        let name = self.trackers.borrow_mut().blocks(url, page, kind, day_of((self.now)()))?;
        self.is_on(page).then_some(name)
    }

    pub fn wants(&self, url: &str, page: &str) -> bool {
        self.privacy.borrow().block_followers && self.trackers.borrow().wants(url, page)
    }

    pub fn recognised(&self, url: &str, page: &str) {
        self.trackers.borrow_mut().recognised(url, page, day_of((self.now)()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: &str = "https://px.follower.example/i.gif";

    fn learned() -> Trackers {
        let mut t = Trackers::default();
        for page in ["https://one.example/", "https://two.example/", "https://three.example/"] {
            t.recognised(T, page, 100);
        }
        t
    }

    #[test]
    fn the_list_is_sorted() {
        assert!(NEEDED.is_sorted());
    }

    #[test]
    fn three_websites_make_a_tracker() {
        let mut t = Trackers::default();
        t.recognised(T, "https://one.example/a", 100);
        t.recognised(T, "https://www.one.example/b", 100);
        t.recognised(T, "https://two.example/", 100);
        t.recognised(T, "https://two.co.uk/", 100);
        t.recognised(T, "https://follower.example/", 100);
        assert!(t.names().is_empty(), "the same owner counts once, and nobody follows on their own site");
        t.recognised("https://other.follower.example/x", "https://three.example/", 100);
        assert_eq!(t.names(), ["follower.example"]);
        assert!(t.suspects.is_empty(), "the websites are not kept");
        assert!(t.take_dirty() && !t.take_dirty());
    }

    #[test]
    fn a_tracker_is_blocked_only_on_other_websites_and_never_as_a_page() {
        let mut t = learned();
        let page = "https://new.example/";
        assert_eq!(t.blocks(T, page, ResourceType::Image, 101).as_deref(), Some("follower.example"));
        assert_eq!(t.blocks(T, "https://www.follower.example/", ResourceType::Image, 101), None);
        assert_eq!(t.blocks(T, "https://follower.co.uk/", ResourceType::Image, 101), None);
        assert_eq!(t.blocks("https://notfollower.example/", page, ResourceType::Image, 101), None);
        for kind in [ResourceType::Document, ResourceType::Subdocument, ResourceType::Stylesheet, ResourceType::Font] {
            assert_eq!(t.blocks(T, page, kind, 101), None);
        }
    }

    #[test]
    fn what_websites_need_and_the_local_network_are_never_learned() {
        let mut t = Trackers::default();
        for url in ["https://js.stripe.com/v3", "https://www.google.com/recaptcha/api.js", "http://192.168.1.1/a", "http://localhost/"] {
            for page in ["https://one.example/", "https://two.example/", "https://three.example/"] {
                t.recognised(url, page, 100);
            }
        }
        assert_eq!(t, Trackers::default());
    }

    #[test]
    fn only_a_number_for_one_person_counts() {
        assert!(sent_identifies("lang=en; uid=8f3a91c7d2e04b"));
        assert!(set_identifies("uid=8f3a91c7d2e04b; Path=/; Max-Age=31536000"));
        assert!(set_identifies("uid=8f3a91c7d2e04b; expires=Fri, 01 Jan 2027 00:00:00 GMT; Secure"));
        for header in ["lang=en", "consent=accepted-all", "seen=1111111111111", "__cf_bm=8f3a91c7d2e04b", "", "=", "é=ééééééééé"] {
            assert!(!sent_identifies(header), "{header}");
        }
        for header in ["uid=8f3a91c7d2e04b", "uid=8f3a91c7d2e04b; Max-Age=0", "uid=; Max-Age=99", "Max-Age=99"] {
            assert!(!set_identifies(header), "{header}");
        }
    }

    #[test]
    fn old_trackers_are_forgotten_and_the_file_stays_small() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(TRACKERS_FILE);
        crate::config::save_json(&path, &learned()).unwrap();
        assert_eq!(Trackers::load(&path, 100 + KEPT_DAYS).names(), ["follower.example"]);
        assert!(Trackers::load(&path, 101 + KEPT_DAYS).names().is_empty());
        assert!(Trackers::load(&dir.path().join("none"), 1).names().is_empty());
        let mut t = Trackers::default();
        for i in 0..MAX_ENTRIES as u32 + 5 {
            t.recognised(&format!("https://t{i}.example/"), "https://one.example/", i);
        }
        assert_eq!(t.suspects.len(), MAX_ENTRIES);
        assert!(!t.suspects.contains_key("t0.example"));
    }

    #[test]
    fn erasing_the_history_leaves_no_website_in_the_file() {
        let mut t = learned();
        t.recognised("https://another.example/", "https://secret.example/", 100);
        t.take_dirty();
        t.forget_sites();
        assert!(t.take_dirty());
        assert!(!serde_json::to_string(&t).unwrap().contains("secret"));
        assert_eq!(t.names(), ["follower.example"]);
        t.forget();
        assert!(t.names().is_empty() && t.take_dirty());
    }

    #[test]
    fn the_switches_decide() {
        let privacy = Rc::new(RefCell::new(PrivacySettings::standard()));
        let guard = TrackerGuard::new(Rc::new(RefCell::new(learned())), Rc::clone(&privacy), || 101 * 86_400);
        let page = "https://www.new.example/x";
        let blocked = || guard.blocks(T, page, ResourceType::Script).is_some();
        assert!(blocked());
        let site = |ex| privacy.borrow_mut().set_site_exception("new.example", ex);
        site(crate::privacy::SiteException { allow_followers: true, ..Default::default() });
        assert!(!blocked());
        assert!(guard.blocks(T, "https://else.example/", ResourceType::Script).is_some());
        site(crate::privacy::SiteException { pause_adblock: true, ..Default::default() });
        assert!(blocked(), "the ad blocker has a switch of its own");
        site(crate::privacy::SiteException::default());
        assert!(blocked());
        privacy.borrow_mut().block_followers = false;
        assert!(!blocked() && !guard.wants("https://x.example/", page));
    }
}
