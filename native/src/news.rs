use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Structured news item produced by war, foreign and cabinet systems. Mirrors
/// the web `NewsItem` (minus id/dateStr) and is rendered into `NewsLog` text.
#[derive(Clone, Debug, PartialEq)]
pub struct NewsDraft {
    pub day: u32,
    pub category: &'static str,
    pub severity: &'static str,
    pub title: String,
    pub body: String,
    pub nation_iso: String,
}

impl NewsDraft {
    pub fn text(&self) -> String {
        format!("{} — {}", self.title, self.body)
    }
}

/// Structured entry exposed to the ticker/News tab (web `NewsItem` without id
/// and dateStr; the formatted date is derived from `day`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NewsItem {
    pub day: u32,
    pub category: String,
    pub severity: String,
    pub title: String,
    pub body: String,
    pub nation_iso: String,
}

impl NewsItem {
    fn from_draft(draft: &NewsDraft) -> Self {
        Self {
            day: draft.day,
            category: draft.category.to_string(),
            severity: draft.severity.to_string(),
            title: draft.title.clone(),
            body: draft.body.clone(),
            nation_iso: draft.nation_iso.clone(),
        }
    }

    /// Parse the backward-compatible tuple text produced by `push_draft` /
    /// `push`: `[category · severity] title — body`. Plain legacy text without
    /// the prefix falls back to `general` / `info` / title-only.
    fn parse(day: u32, text: &str) -> Self {
        if let Some(rest) = text.strip_prefix('[') {
            if let Some((meta, message)) = rest.split_once("] ") {
                if let Some((category, severity)) = meta.split_once(" · ") {
                    let (title, body) = message
                        .split_once(" — ")
                        .map(|(title, body)| (title.to_string(), body.to_string()))
                        .unwrap_or_else(|| (message.to_string(), String::new()));
                    return Self {
                        day,
                        category: category.to_string(),
                        severity: severity.to_string(),
                        title,
                        body,
                        nation_iso: String::new(),
                    };
                }
            }
        }
        Self {
            day,
            category: "general".into(),
            severity: "info".into(),
            title: text.to_string(),
            body: String::new(),
            nation_iso: String::new(),
        }
    }

    fn render_text(&self) -> String {
        format!(
            "[{} · {}] {}",
            self.category,
            self.severity,
            self.title_body()
        )
    }

    fn title_body(&self) -> String {
        if self.body.is_empty() {
            self.title.clone()
        } else {
            format!("{} — {}", self.title, self.body)
        }
    }
}

/// Normalize a headline for same-day deduplication (`#186`, `#247`),
/// stripping `"Crisi — "` / `"Crisi: "` prefixes so near-duplicates collapse.
pub fn normalize_headline_key(title: &str) -> String {
    let trimmed = title.trim();
    let lower = trimmed.to_lowercase();
    let stripped = lower
        .strip_prefix("crisi — ")
        .or_else(|| lower.strip_prefix("crisi - "))
        .or_else(|| lower.strip_prefix("crisi: "))
        .unwrap_or(&lower);
    stripped.trim().to_string()
}

/// Categories eligible for the «Edizione straordinaria» cut-in (`#247`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BreakingCategory {
    WarDeclared,
    PopularRevolt,
    Assassination,
    HeadOfStateDeath,
    SovereignDefault,
    GovernmentFall,
}

impl BreakingCategory {
    pub fn label(self) -> &'static str {
        match self {
            Self::WarDeclared => "GUERRA DICHIARATA",
            Self::PopularRevolt => "RIVOLTA POPOLARE",
            Self::Assassination => "ATTENTATO",
            Self::HeadOfStateDeath => "CAPO DI STATO",
            Self::SovereignDefault => "DEFAULT SOVRANO",
            Self::GovernmentFall => "CRISI DI GOVERNO",
        }
    }

    pub fn target_tab(self) -> &'static str {
        match self {
            Self::WarDeclared => "war",
            Self::PopularRevolt | Self::GovernmentFall => "politics",
            Self::SovereignDefault => "economy",
            Self::Assassination | Self::HeadOfStateDeath => "news",
        }
    }
}

/// One «Edizione straordinaria» cut-in item queued for the player (`#247`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BreakingNewsItem {
    pub key: String,
    pub day: u32,
    pub category: BreakingCategory,
    pub title: String,
    pub context_line_1: String,
    pub context_line_2: String,
    pub player_effect: String,
    #[serde(default)]
    pub nation_iso: String,
    #[serde(default)]
    pub target_tab: String,
}

/// Scheduled world shock announced earlier via a warning rumor in the ticker (`#247`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PendingWorldShock {
    pub trigger_day: u32,
    pub nation_iso: String,
    pub kind: BreakingCategory,
    pub succeeds: bool,
}

/// Minimum spacing (in days) between two random world shocks (`#247`).
pub const MIN_SHOCK_COOLDOWN_DAYS: u32 = 180;

/// Persistent queue and random-shock scheduler saved in `NativeSave` (`#247`).
#[derive(Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BreakingNewsState {
    pub queue: Vec<BreakingNewsItem>,
    pub last_shock_day: u32,
    pub pending_shock: Option<PendingWorldShock>,
    pub seen_keys: Vec<String>,
}

impl BreakingNewsState {
    const MAX_SEEN: usize = 64;

    pub fn enqueue(&mut self, item: BreakingNewsItem) {
        if self.seen_keys.iter().any(|k| k == &item.key)
            || self.queue.iter().any(|existing| existing.key == item.key)
        {
            return;
        }
        self.seen_keys.push(item.key.clone());
        if self.seen_keys.len() > Self::MAX_SEEN {
            let drop = self.seen_keys.len() - Self::MAX_SEEN;
            self.seen_keys.drain(0..drop);
        }
        self.queue.push(item);
    }

    pub fn dismiss_front(&mut self) -> Option<BreakingNewsItem> {
        if self.queue.is_empty() {
            None
        } else {
            Some(self.queue.remove(0))
        }
    }

    pub fn front(&self) -> Option<&BreakingNewsItem> {
        self.queue.first()
    }

    /// Promote eligible high-severity drafts into the breaking-news queue (`#247`).
    pub fn maybe_enqueue_from_draft(&mut self, draft: &NewsDraft, player_iso: &str) {
        if let Some(item) = classify_breaking_news(draft, player_iso) {
            self.enqueue(item);
        }
    }
}

/// Classify whether a `NewsDraft` qualifies for the «Edizione straordinaria»
/// cut-in. Ordinary news stays strictly in the ticker (`#247`).
pub fn classify_breaking_news(draft: &NewsDraft, player_iso: &str) -> Option<BreakingNewsItem> {
    if draft.severity != "critical" {
        return None;
    }
    let title_l = draft.title.to_lowercase();
    let body_l = draft.body.to_lowercase();
    let category = if draft.category == "war"
        && (title_l.contains("guerra")
            || title_l.contains("dichiara")
            || title_l.contains("invasione"))
    {
        BreakingCategory::WarDeclared
    } else if title_l.contains("rivolta") || body_l.contains("rivolta popolare") {
        BreakingCategory::PopularRevolt
    } else if title_l.contains("attentato") {
        BreakingCategory::Assassination
    } else if title_l.contains("morte del ")
        || title_l.contains("muore il ")
        || title_l.contains("scomparso il ")
    {
        BreakingCategory::HeadOfStateDeath
    } else if title_l.contains("default") || title_l.contains("troika") {
        BreakingCategory::SovereignDefault
    } else if title_l.contains("caduta del governo") || title_l.contains("governo cade") {
        BreakingCategory::GovernmentFall
    } else {
        return None;
    };
    let (line1, line2) = match draft.body.split_once(". ") {
        Some((a, b)) => (format!("{a}."), b.to_string()),
        None => (draft.body.clone(), String::new()),
    };
    let player_effect = if draft.nation_iso == player_iso {
        "Impatto diretto sul tuo Paese: controlla subito la scheda indicata.".into()
    } else {
        "Impatto indiretto su mercati, stabilità regionale e relazioni diplomatiche.".into()
    };
    let key = format!(
        "{}:{}:{}",
        draft.day,
        category.label(),
        normalize_headline_key(&draft.title)
    );
    Some(BreakingNewsItem {
        key,
        day: draft.day,
        category,
        title: draft.title.clone(),
        context_line_1: line1,
        context_line_2: line2,
        player_effect,
        nation_iso: draft.nation_iso.clone(),
        target_tab: category.target_tab().to_string(),
    })
}

/// In-memory news feed: (day, text) entries, oldest first.
/// Persisted in saves as `Vec<(u32, String)>` via `to_save_items`/`from_save_items`,
/// with the structured entries beside it since 1.8.0: the text alone loses the
/// nation and cannot tell a dash in the title from the start of the body.
/// Structured entries stay in sync with the flattened tuples (parsed on legacy
/// load) so the ticker/News tab can read day/category/severity/title/body/nation.
#[derive(Resource, Default)]
pub struct NewsLog {
    pub items: Vec<(u32, String)>,
    structured: Vec<NewsItem>,
}

impl NewsLog {
    const MAX_ITEMS: usize = 100;

    fn push_entry(&mut self, text: String, entry: NewsItem) {
        let day = entry.day;
        let key = normalize_headline_key(&entry.title);
        if !key.is_empty()
            && self.structured.iter().any(|existing| {
                existing.day == day && normalize_headline_key(&existing.title) == key
            })
        {
            return;
        }
        self.items.push((day, text));
        self.structured.push(entry);
        while self.items.len() > Self::MAX_ITEMS {
            self.items.remove(0);
        }
        while self.structured.len() > Self::MAX_ITEMS {
            self.structured.remove(0);
        }
    }

    pub fn clear(&mut self) {
        self.items.clear();
        self.structured.clear();
    }

    pub fn push(&mut self, day: u32, text: String) {
        let entry = NewsItem::parse(day, &text);
        self.push_entry(text, entry);
    }

    /// Push a structured draft using the backward-compatible tuple format with
    /// category/severity prefixed so the UI and saves keep the metadata.
    pub fn push_draft(&mut self, draft: &NewsDraft) {
        let entry = NewsItem::from_draft(draft);
        let text = entry.render_text();
        self.push_entry(text, entry);
    }

    pub fn push_drafts(&mut self, drafts: &[NewsDraft]) {
        for draft in drafts {
            self.push_draft(draft);
        }
    }

    /// Push a structured item (keeps `nation_iso` in memory; the save tuple
    /// keeps category/severity/title/body through the prefixed text).
    #[cfg(test)]
    pub fn push_item(&mut self, item: &NewsItem) {
        let text = item.render_text();
        self.push_entry(text, item.clone());
    }

    /// Oldest-first structured entries (same order as `items`).
    pub fn structured_items(&self) -> &[NewsItem] {
        &self.structured
    }

    /// Newest-first structured items, matching web `world.news.slice(0, limit)`.
    pub fn latest_items(&self, limit: usize) -> Vec<NewsItem> {
        self.structured.iter().rev().take(limit).cloned().collect()
    }

    pub fn to_save_items(&self) -> Vec<(u32, String)> {
        self.items.clone()
    }

    pub fn from_save_items(items: Vec<(u32, String)>) -> Self {
        let mut log = Self::default();
        for (day, text) in items {
            log.push(day, text);
        }
        log
    }

    /// `structured` is empty in saves older than 1.8.0: the text is parsed.
    pub fn restore(items: Vec<(u32, String)>, structured: Vec<NewsItem>) -> Self {
        let mut log = Self::from_save_items(items);
        if structured.len() == log.items.len() {
            log.structured = structured;
        }
        log
    }
}

#[cfg(test)]
mod tests {
    use super::{NewsDraft, NewsItem, NewsLog};

    #[test]
    fn push_keeps_newest_and_caps_at_100() {
        let mut log = NewsLog::default();
        for day in 0..105 {
            log.push(day, format!("news {day}"));
        }
        assert_eq!(log.items.len(), 100);
        assert_eq!(log.items.first().unwrap().0, 5);
        assert_eq!(log.items.last().unwrap(), &(104, "news 104".to_string()));
        assert_eq!(log.structured_items().len(), 100);
        assert_eq!(log.structured_items().first().unwrap().title, "news 5");
        assert_eq!(log.structured_items()[0].category, "general");
    }

    #[test]
    fn push_draft_prefixes_category_and_severity() {
        let mut log = NewsLog::default();
        log.push_draft(&NewsDraft {
            day: 12,
            category: "politics",
            severity: "warning",
            title: "Titolo".into(),
            body: "Corpo".into(),
            nation_iso: "380".into(),
        });
        assert_eq!(
            log.items[0],
            (12, "[politics · warning] Titolo — Corpo".to_string())
        );
        let entry = &log.structured_items()[0];
        assert_eq!(entry.day, 12);
        assert_eq!(entry.category, "politics");
        assert_eq!(entry.severity, "warning");
        assert_eq!(entry.title, "Titolo");
        assert_eq!(entry.body, "Corpo");
        assert_eq!(entry.nation_iso, "380");
    }

    #[test]
    fn legacy_save_tuples_parse_into_structured_entries() {
        let loaded = NewsLog::from_save_items(vec![
            (3, "notizia legacy senza prefisso".to_string()),
            (5, "[war · critical] Fronte caldo — Dettagli".to_string()),
        ]);
        let entries = loaded.structured_items();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].title, "notizia legacy senza prefisso");
        assert_eq!(entries[0].category, "general");
        assert_eq!(entries[0].severity, "info");
        assert_eq!(entries[0].body, "");
        assert_eq!(entries[1].category, "war");
        assert_eq!(entries[1].severity, "critical");
        assert_eq!(entries[1].title, "Fronte caldo");
        assert_eq!(entries[1].body, "Dettagli");
        assert_eq!(entries[1].nation_iso, "");
    }

    #[test]
    fn structured_item_roundtrips_through_save_text() {
        let mut log = NewsLog::default();
        log.push_item(&NewsItem {
            day: 0,
            category: "energy".into(),
            severity: "warning".into(),
            title: "Rete al 98%".into(),
            body: "Dettaglio".into(),
            nation_iso: "380".into(),
        });
        assert_eq!(
            log.items[0],
            (0, "[energy · warning] Rete al 98% — Dettaglio".to_string())
        );
        let reloaded = NewsLog::from_save_items(log.to_save_items());
        let entry = &reloaded.structured_items()[0];
        assert_eq!(entry.title, "Rete al 98%");
        assert_eq!(entry.body, "Dettaglio");
        assert_eq!(entry.category, "energy");
        assert_eq!(entry.severity, "warning");
        assert_eq!(log.latest_items(1)[0].nation_iso, "380");
    }

    #[test]
    fn deduplicates_same_day_crisis_prefixed_headlines() {
        let mut log = NewsLog::default();
        log.push_draft(&NewsDraft {
            day: 61,
            category: "energy",
            severity: "warning",
            title: "Tensione sui Gasdotti europei".into(),
            body: "Scorte in calo".into(),
            nation_iso: "380".into(),
        });
        log.push_draft(&NewsDraft {
            day: 61,
            category: "energy",
            severity: "critical",
            title: "Crisi — Tensione sui Gasdotti europei".into(),
            body: "Allerta scaduta".into(),
            nation_iso: "380".into(),
        });
        log.push_draft(&NewsDraft {
            day: 62,
            category: "energy",
            severity: "critical",
            title: "Crisi — Tensione sui Gasdotti europei".into(),
            body: "Giorno successivo".into(),
            nation_iso: "380".into(),
        });
        assert_eq!(log.structured_items().len(), 2);
        assert_eq!(log.structured_items()[0].day, 61);
        assert_eq!(log.structured_items()[1].day, 62);
    }

    #[test]
    fn breaking_news_filters_severity_and_deduplicates_across_reload() {
        use super::{classify_breaking_news, BreakingCategory, BreakingNewsState};

        let ordinary = NewsDraft {
            day: 10,
            category: "economy",
            severity: "warning",
            title: "Inflazione in lieve aumento".into(),
            body: "Prezzi energetici stabili.".into(),
            nation_iso: "380".into(),
        };
        assert!(classify_breaking_news(&ordinary, "380").is_none());

        let minor_crit = NewsDraft {
            day: 10,
            category: "energy",
            severity: "critical",
            title: "Rete elettrica in calo".into(),
            body: "Domanda elevata.".into(),
            nation_iso: "380".into(),
        };
        assert!(classify_breaking_news(&minor_crit, "380").is_none());

        let war = NewsDraft {
            day: 12,
            category: "war",
            severity: "critical",
            title: "Guerra dichiarata contro la Tunisia".into(),
            body: "Le truppe hanno varcato il confine. I mercati reagiscono.".into(),
            nation_iso: "380".into(),
        };
        let item = classify_breaking_news(&war, "380").expect("eligible breaking");
        assert_eq!(item.category, BreakingCategory::WarDeclared);
        assert_eq!(item.context_line_1, "Le truppe hanno varcato il confine.");
        assert_eq!(item.context_line_2, "I mercati reagiscono.");

        let mut state = BreakingNewsState::default();
        state.enqueue(item.clone());
        state.enqueue(item.clone());
        assert_eq!(state.queue.len(), 1);
        let json = serde_json::to_string(&state).expect("serialize");
        let mut reloaded: BreakingNewsState = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(reloaded.queue.len(), 1);
        reloaded.dismiss_front();
        assert!(reloaded.queue.is_empty());
        // Must not re-enqueue after reload + dismissal.
        reloaded.enqueue(item);
        assert!(reloaded.queue.is_empty());
    }
}
