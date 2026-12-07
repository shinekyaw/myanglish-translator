use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::RwLock;

/// Local, offline-only adaptive learning store.
/// Tracks user's preferred Myanglish -> Myanmar mappings and personal word bigrams.
pub struct PersonalStore {
    storage_path: Option<PathBuf>,
    word_counts: RwLock<HashMap<(String, String), u32>>,
    bigram_counts: RwLock<HashMap<(String, String), u32>>,
}

impl PersonalStore {
    pub fn open(storage_dir: &str) -> Self {
        let storage_path = if storage_dir.trim().is_empty() {
            None
        } else {
            let dir = PathBuf::from(storage_dir);
            let _ = fs::create_dir_all(&dir);
            Some(dir.join("personal_dict.tsv"))
        };

        let store = Self {
            storage_path,
            word_counts: RwLock::new(HashMap::new()),
            bigram_counts: RwLock::new(HashMap::new()),
        };
        store.load_from_disk();
        store
    }

    fn load_from_disk(&self) {
        let Some(path) = &self.storage_path else {
            return;
        };
        let Ok(contents) = fs::read_to_string(path) else {
            return;
        };
        let mut words = self.word_counts.write().unwrap();
        let mut bigrams = self.bigram_counts.write().unwrap();
        for line in contents.lines() {
            let mut parts = line.split('\t');
            match (parts.next(), parts.next(), parts.next(), parts.next()) {
                (Some("W"), Some(k), Some(v), Some(c)) => {
                    if let Ok(count) = c.parse::<u32>() {
                        words.insert((k.to_string(), v.to_string()), count);
                    }
                }
                (Some("B"), Some(prev), Some(next), Some(c)) => {
                    if let Ok(count) = c.parse::<u32>() {
                        bigrams.insert((prev.to_string(), next.to_string()), count);
                    }
                }
                _ => {}
            }
        }
    }

    fn save_to_disk(&self) {
        let Some(path) = &self.storage_path else {
            return;
        };
        let mut out = String::new();
        {
            let words = self.word_counts.read().unwrap();
            for ((k, v), c) in words.iter() {
                if !k.contains('\t') && !v.contains('\t') && !k.contains('\n') && !v.contains('\n') {
                    out.push_str(&format!("W\t{k}\t{v}\t{c}\n"));
                }
            }
        }
        {
            let bigrams = self.bigram_counts.read().unwrap();
            for ((p, n), c) in bigrams.iter() {
                if !p.contains('\t') && !n.contains('\t') && !p.contains('\n') && !n.contains('\n') {
                    out.push_str(&format!("B\t{p}\t{n}\t{c}\n"));
                }
            }
        }
        let _ = fs::write(path, out);
    }

    pub fn record(&self, latin_lower: &str, chosen: &str, prev_context: &str) {
        let key = latin_lower.trim();
        let val = chosen.trim();
        if key.is_empty() || val.is_empty() {
            return;
        }
        {
            let mut words = self.word_counts.write().unwrap();
            let entry = words.entry((key.to_string(), val.to_string())).or_insert(0);
            *entry = (*entry).saturating_add(1);
        }
        let prev = prev_context.trim();
        if !prev.is_empty() {
            let mut bigrams = self.bigram_counts.write().unwrap();
            let entry = bigrams
                .entry((prev.to_string(), val.to_string()))
                .or_insert(0);
            *entry = (*entry).saturating_add(1);
        }
        self.save_to_disk();
    }

    pub fn word_boost(&self, latin_lower: &str, candidate: &str) -> i64 {
        let words = self.word_counts.read().unwrap();
        let count = words
            .get(&(latin_lower.to_string(), candidate.to_string()))
            .copied()
            .unwrap_or(0);
        // Strong but bounded boost so repeated personal preference wins ties and close variants
        (count as i64 * 1200).min(12000)
    }

    pub fn bigram_boost(&self, prev_context: &str, candidate: &str) -> i64 {
        if prev_context.is_empty() {
            return 0;
        }
        let bigrams = self.bigram_counts.read().unwrap();
        let count = bigrams
            .get(&(prev_context.to_string(), candidate.to_string()))
            .copied()
            .unwrap_or(0);
        (count as i64 * 900).min(9000)
    }

    pub fn matching_learned(&self, latin_lower: &str) -> Vec<(String, i64)> {
        let words = self.word_counts.read().unwrap();
        let mut out = Vec::new();
        for ((k, v), &c) in words.iter() {
            if k == latin_lower {
                out.push((v.clone(), (c as i64 * 1400).min(14000)));
            }
        }
        out
    }

    pub fn clear(&self) {
        self.word_counts.write().unwrap().clear();
        self.bigram_counts.write().unwrap().clear();
        if let Some(path) = &self.storage_path {
            let _ = fs::remove_file(path);
        }
    }
}
