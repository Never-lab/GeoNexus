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
#[allow(dead_code)]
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
    #[allow(dead_code)]
    pub fn push_item(&mut self, item: &NewsItem) {
        let text = item.render_text();
        self.push_entry(text, item.clone());
    }

    /// Oldest-first structured entries (same order as `items`).
    #[allow(dead_code)]
    pub fn structured_items(&self) -> &[NewsItem] {
        &self.structured
    }

    /// Newest-first structured items, matching web `world.news.slice(0, limit)`.
    #[allow(dead_code)]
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
}
