use bevy::prelude::*;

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
    use super::NewsLog;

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
}
