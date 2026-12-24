use bevy::prelude::*;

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

/// In-memory news feed: (day, text) entries, oldest first.
/// Persisted in saves as `Vec<(u32, String)>` via `to_save_items`/`from_save_items`.
#[derive(Resource, Default)]
pub struct NewsLog {
    pub items: Vec<(u32, String)>,
}

impl NewsLog {
    const MAX_ITEMS: usize = 100;

    pub fn push(&mut self, day: u32, text: String) {
        self.items.push((day, text));
        while self.items.len() > Self::MAX_ITEMS {
            self.items.remove(0);
        }
    }

    /// Push a structured draft using the backward-compatible tuple format with
    /// category/severity prefixed so the UI and saves keep the metadata.
    pub fn push_draft(&mut self, draft: &NewsDraft) {
        let text = format!("[{} · {}] {}", draft.category, draft.severity, draft.text());
        self.push(draft.day, text);
    }

    pub fn push_drafts(&mut self, drafts: &[NewsDraft]) {
        for draft in drafts {
            self.push_draft(draft);
        }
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
}

#[cfg(test)]
mod tests {
    use super::{NewsDraft, NewsLog};

    #[test]
    fn push_keeps_newest_and_caps_at_100() {
        let mut log = NewsLog::default();
        for day in 0..105 {
            log.push(day, format!("news {day}"));
        }
        assert_eq!(log.items.len(), 100);
        assert_eq!(log.items.first().unwrap().0, 5);
        assert_eq!(log.items.last().unwrap(), &(104, "news 104".to_string()));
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
    }
}
