//! Memory Saver: decides which background tabs should be put to sleep.
//!
//! Sleeping a tab means the window layer drops its `WebView` (freeing the web
//! engine's memory for it) and keeps only its URL and title. The decision logic
//! lives here, free of any engine types, so it can be tested precisely.

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::tabs::{Tab, TabId, TabState};

/// How often the event loop checks for tabs to put to sleep.
pub const CHECK_INTERVAL: Duration = Duration::from_secs(30);

/// "Sleep inactive tabs after" choices shown in Settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SleepAfter {
    #[serde(rename = "1m")]
    Minutes1,
    #[serde(rename = "2m")]
    Minutes2,
    #[serde(rename = "5m")]
    Minutes5,
    #[serde(rename = "10m")]
    Minutes10,
    #[default]
    #[serde(rename = "15m")]
    Minutes15,
    #[serde(rename = "30m")]
    Minutes30,
    #[serde(rename = "1h")]
    Hour1,
    #[serde(rename = "never")]
    Never,
}

impl SleepAfter {
    pub fn duration(self) -> Option<Duration> {
        let minutes = match self {
            SleepAfter::Minutes1 => 1,
            SleepAfter::Minutes2 => 2,
            SleepAfter::Minutes5 => 5,
            SleepAfter::Minutes10 => 10,
            SleepAfter::Minutes15 => 15,
            SleepAfter::Minutes30 => 30,
            SleepAfter::Hour1 => 60,
            SleepAfter::Never => return None,
        };
        Some(Duration::from_secs(minutes * 60))
    }
}

/// "Keep awake at most": how many tabs may be awake at once, the open one included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AwakeLimit {
    #[default]
    #[serde(rename = "off")]
    Off,
    #[serde(rename = "3")]
    Three,
    #[serde(rename = "5")]
    Five,
    #[serde(rename = "8")]
    Eight,
}

impl AwakeLimit {
    pub fn count(self) -> Option<usize> {
        match self {
            AwakeLimit::Off => None,
            AwakeLimit::Three => Some(3),
            AwakeLimit::Five => Some(5),
            AwakeLimit::Eight => Some(8),
        }
    }
}

/// The limit leaves a tab alone for this long after it was left or opened.
pub const LIMIT_GRACE: Duration = Duration::from_secs(30);
/// A tab that had something unsaved is not asked again for this long because of the limit.
pub const LIMIT_ASK_AGAIN: Duration = Duration::from_secs(5 * 60);

/// The user's Memory Saver preferences.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SleepPolicy {
    pub enabled: bool,
    pub after: SleepAfter,
    pub limit: AwakeLimit,
    pub keep_pinned_awake: bool,
}

impl SleepPolicy {
    /// A tab may sleep only if it is in the background, is not a pinned tab
    /// the user wants kept awake, and is not playing sound (music or video
    /// would stop).
    fn may_sleep(&self, tab: &Tab) -> bool {
        tab.state == TabState::Background && !(tab.pinned && self.keep_pinned_awake) && !tab.playing_audio
    }
}

/// Background tabs whose inactivity exceeded the configured limit.
pub fn tabs_due_for_sleep(tabs: &[Tab], policy: &SleepPolicy, now: Instant) -> Vec<TabId> {
    if !policy.enabled {
        return Vec::new();
    }
    let Some(limit) = policy.after.duration() else {
        return Vec::new();
    };
    tabs.iter()
        .filter(|t| policy.may_sleep(t))
        .filter(|t| now.saturating_duration_since(t.keep_awake_from.unwrap_or(t.last_active_at).max(t.last_active_at)) >= limit)
        .map(|t| t.id)
        .collect()
}

/// Background tabs to put to sleep because too many are awake, the one left longest ago first.
/// `has_page` says which tabs hold a page in memory: a New Tab page has none of its own.
pub fn tabs_over_limit(tabs: &[Tab], policy: &SleepPolicy, now: Instant, has_page: impl Fn(&Tab) -> bool) -> Vec<TabId> {
    let Some(limit) = policy.limit.count().filter(|_| policy.enabled) else {
        return Vec::new();
    };
    let awake = tabs.iter().filter(|t| t.is_awake() && has_page(t)).count();
    let mut candidates: Vec<&Tab> = tabs
        .iter()
        .filter(|t| policy.may_sleep(t) && !t.loading && has_page(t))
        .filter(|t| now.saturating_duration_since(t.last_active_at) >= LIMIT_GRACE)
        .filter(|t| t.keep_awake_from.is_none_or(|from| now.saturating_duration_since(from) >= LIMIT_ASK_AGAIN))
        .collect();
    candidates.sort_by_key(|t| t.last_active_at);
    candidates.iter().take(awake.saturating_sub(limit)).map(|t| t.id).collect()
}

/// "Sleep Inactive Tabs Now": every background tab, regardless of time.
/// Works even when the automatic timer is off, since the user asked for it.
pub fn tabs_to_sleep_now(tabs: &[Tab], policy: &SleepPolicy) -> Vec<TabId> {
    tabs.iter().filter(|t| policy.may_sleep(t)).map(|t| t.id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabs::{Placement, TabManager};

    const MIN: Duration = Duration::from_secs(60);

    fn policy(after: SleepAfter) -> SleepPolicy {
        SleepPolicy { enabled: true, after, limit: AwakeLimit::Off, keep_pinned_awake: true }
    }

    /// Three tabs: `a` active, `b` and `c` in the background since `t0`.
    fn setup(t0: Instant) -> (TabManager, TabId, TabId, TabId) {
        let mut m = TabManager::new();
        let a = m.open("a", "a", Placement::End, false, false, t0);
        let b = m.open("b", "b", Placement::End, false, false, t0);
        let c = m.open("c", "c", Placement::End, false, false, t0);
        m.activate(a, t0);
        (m, a, b, c)
    }

    #[test]
    fn the_limit_takes_the_tab_left_longest_ago_and_spares_the_rest() {
        let t0 = Instant::now();
        let mut m = TabManager::new();
        let ids: Vec<TabId> = (0..6).map(|i| m.open(&format!("t{i}"), "", Placement::End, false, false, t0)).collect();
        for (i, id) in ids.iter().enumerate() {
            m.activate(*id, t0 + Duration::from_secs(i as u64));
        }
        // Tab 5 is open; 0 was left first.
        for t in ids.iter() {
            m.get_mut(*t).unwrap().loading = false;
        }
        let p = SleepPolicy { limit: AwakeLimit::Three, ..policy(SleepAfter::Never) };
        let over = |m: &TabManager, p: &SleepPolicy, at| tabs_over_limit(m.tabs(), p, t0 + at, |_| true);
        assert_eq!(over(&m, &p, 5 * MIN), ids[..3]);
        assert!(over(&m, &SleepPolicy { limit: AwakeLimit::Off, ..p }, 5 * MIN).is_empty());
        assert!(over(&m, &SleepPolicy { limit: AwakeLimit::Eight, ..p }, 5 * MIN).is_empty());
        assert!(over(&m, &SleepPolicy { enabled: false, ..p }, 5 * MIN).is_empty());
        assert!(over(&m, &p, Duration::from_secs(10)).is_empty(), "just left");
        // Sound, a page that still loads, a pinned tab and one with unsaved text stay awake.
        m.get_mut(ids[0]).unwrap().playing_audio = true;
        m.get_mut(ids[1]).unwrap().loading = true;
        m.get_mut(ids[2]).unwrap().keep_awake_from = Some(t0 + 4 * MIN);
        assert_eq!(over(&m, &p, 5 * MIN), [ids[3], ids[4]]);
        assert_eq!(over(&m, &p, 10 * MIN), ids[2..5], "asked again later");
        m.set_pinned(ids[3], true);
        assert!(!over(&m, &p, 5 * MIN).contains(&ids[3]));
        // Tabs without a page of their own don't count.
        assert!(tabs_over_limit(m.tabs(), &p, t0 + 5 * MIN, |t| t.id == ids[5] || t.id == ids[4]).is_empty());
    }

    #[test]
    fn durations() {
        assert_eq!(SleepAfter::Minutes1.duration(), Some(MIN));
        assert_eq!(SleepAfter::Minutes2.duration(), Some(2 * MIN));
        assert_eq!(SleepAfter::Minutes5.duration(), Some(5 * MIN));
        assert_eq!(SleepAfter::Hour1.duration(), Some(60 * MIN));
        assert_eq!(SleepAfter::Never.duration(), None);
    }

    #[test]
    fn nothing_sleeps_before_the_limit() {
        let t0 = Instant::now();
        let (m, ..) = setup(t0);
        assert!(tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Minutes5), t0 + 4 * MIN).is_empty());
    }

    #[test]
    fn background_tabs_sleep_after_the_limit_but_not_the_active_one() {
        let t0 = Instant::now();
        let (m, a, b, c) = setup(t0);
        let due = tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Minutes5), t0 + 5 * MIN);
        assert_eq!(due, vec![b, c]);
        assert!(!due.contains(&a));
    }

    #[test]
    fn a_tab_with_something_unsaved_is_asked_again_later() {
        let t0 = Instant::now();
        let (mut m, _, b, c) = setup(t0);
        m.get_mut(b).unwrap().keep_awake_from = Some(t0 + 5 * MIN);
        let due = |m: &TabManager, at| tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Minutes5), t0 + at * MIN);
        assert_eq!(due(&m, 6), vec![c]);
        assert_eq!(due(&m, 10), vec![b, c]);
    }

    #[test]
    fn last_activity_resets_the_clock() {
        let t0 = Instant::now();
        let (mut m, a, b, c) = setup(t0);
        m.activate(b, t0 + 4 * MIN);
        m.activate(a, t0 + 4 * MIN);
        let due = tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Minutes5), t0 + 6 * MIN);
        assert_eq!(due, vec![c]);
    }

    #[test]
    fn pinned_tabs_respect_keep_awake() {
        let t0 = Instant::now();
        let (mut m, _a, b, c) = setup(t0);
        m.set_pinned(b, true);
        let p = policy(SleepAfter::Minutes5);
        assert_eq!(tabs_due_for_sleep(m.tabs(), &p, t0 + 10 * MIN), vec![c]);
        let p = SleepPolicy { keep_pinned_awake: false, ..p };
        let mut due = tabs_due_for_sleep(m.tabs(), &p, t0 + 10 * MIN);
        due.sort();
        assert_eq!(due, vec![b, c]);
    }

    #[test]
    fn disabled_or_never_sleeps_nothing() {
        let t0 = Instant::now();
        let (m, ..) = setup(t0);
        let off = SleepPolicy { enabled: false, ..policy(SleepAfter::Minutes5) };
        assert!(tabs_due_for_sleep(m.tabs(), &off, t0 + 600 * MIN).is_empty());
        assert!(tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Never), t0 + 600 * MIN).is_empty());
    }

    #[test]
    fn already_sleeping_tabs_are_skipped() {
        let t0 = Instant::now();
        let (mut m, _a, b, c) = setup(t0);
        m.set_sleeping(b);
        assert_eq!(tabs_due_for_sleep(m.tabs(), &policy(SleepAfter::Minutes5), t0 + 9 * MIN), vec![c]);
    }

    #[test]
    fn sleep_now_ignores_time_and_enabled_flag() {
        let t0 = Instant::now();
        let (m, _a, b, c) = setup(t0);
        let off = SleepPolicy { enabled: false, ..policy(SleepAfter::Never) };
        assert_eq!(tabs_to_sleep_now(m.tabs(), &off), vec![b, c]);
    }

    #[test]
    fn tabs_playing_audio_never_sleep() {
        let t0 = Instant::now();
        let (mut m, _a, b, c) = setup(t0);
        m.get_mut(b).unwrap().playing_audio = true;
        let p = policy(SleepAfter::Minutes5);
        assert_eq!(tabs_due_for_sleep(m.tabs(), &p, t0 + 600 * MIN), vec![c]);
        assert_eq!(tabs_to_sleep_now(m.tabs(), &p), vec![c], "Sleep Now also spares it");
        // Once the sound stops, the normal rules apply again.
        m.get_mut(b).unwrap().playing_audio = false;
        assert_eq!(tabs_due_for_sleep(m.tabs(), &p, t0 + 600 * MIN), vec![b, c]);
    }

    #[test]
    fn serde_names_match_settings_values() {
        assert_eq!(serde_json::to_string(&SleepAfter::Minutes30).unwrap(), "\"30m\"");
        assert_eq!(serde_json::from_str::<SleepAfter>("\"never\"").unwrap(), SleepAfter::Never);
    }
}
