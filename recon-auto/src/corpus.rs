use recon_transpile::runtime::DynamicTransition;
use std::collections::HashMap;

/// Source of a corpus entry.
#[derive(Debug, Clone)]
pub enum CorpusSource {
    Generated,
    Mutated,
    Mined,
    UserProvided,
}

/// A single corpus entry — an interesting sequence.
#[derive(Debug, Clone)]
pub struct CorpusEntry {
    pub sequence: Vec<DynamicTransition>,
    pub coverage_bits: Vec<bool>,
    pub priority: u32,
    pub source: CorpusSource,
}

/// Shared corpus of interesting sequences.
#[derive(Debug)]
pub struct Corpus {
    pub entries: Vec<CorpusEntry>,
    pub best_optimization: HashMap<String, (alloy_primitives::I256, Vec<DynamicTransition>)>,
}

impl Corpus {
    pub fn new() -> Self {
        Corpus {
            entries: Vec::new(),
            best_optimization: HashMap::new(),
        }
    }

    /// Add an entry to the corpus.
    pub fn add(&mut self, entry: CorpusEntry) {
        self.entries.push(entry);
    }

    /// Pick a random entry weighted by priority.
    pub fn pick(&self, rng_index: usize) -> Option<&CorpusEntry> {
        if self.entries.is_empty() {
            return None;
        }
        let total: u32 = self.entries.iter().map(|e| e.priority).sum();
        if total == 0 {
            return self.entries.first();
        }
        let target = (rng_index as u32) % total;
        let mut acc = 0u32;
        for entry in &self.entries {
            acc += entry.priority;
            if acc > target {
                return Some(entry);
            }
        }
        self.entries.last()
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl Default for Corpus {
    fn default() -> Self {
        Self::new()
    }
}
