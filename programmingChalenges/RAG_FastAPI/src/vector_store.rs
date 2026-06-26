// vector_store.rs
use usearch::{Index, IndexOptions, MetricKind, ScalarKind};
use std::collections::HashMap;

pub struct VectorStore {
    index: Index,
    texts: HashMap<u64, String>,  // id -> original chunk text
    next_id: u64,
}

impl VectorStore {
    pub fn new(dims: usize) -> Self {
        let options = IndexOptions {
            dimensions: dims,
            metric: MetricKind::Cos,
            quantization: ScalarKind::F32,
            ..Default::default()
        };
        Self {
            index: Index::new(&options).unwrap(),
            texts: HashMap::new(),
            next_id: 0,
        }
    }

    pub fn save(&mut self, vector: &[f32], text: &str) {
        self.index.add(self.next_id, vector).unwrap();
        self.texts.insert(self.next_id, text.to_string());
        self.next_id += 1;
    }

    pub fn search(&self, vector: &[f32], top_k: usize) -> Vec<String> {
        let results = self.index.search(vector, top_k).unwrap();
        results.keys.iter()
            .filter_map(|id| self.texts.get(id).cloned())
            .collect()
    }

    // optional: persist to disk
    pub fn save_to_file(&self, path: &str) {
        self.index.save(path).unwrap();
    }

    pub fn load_from_file(path: &str, dims: usize) -> Self {
        let options = IndexOptions {
            dimensions: dims,
            metric: MetricKind::Cos,
            quantization: ScalarKind::F32,
            ..Default::default()
        };
        let index = Index::new(&options).unwrap();
        index.load(path).unwrap();
        Self {
            index,
            texts: HashMap::new(), // note: texts won't persist, see below
            next_id: 0,
        }
    }
}