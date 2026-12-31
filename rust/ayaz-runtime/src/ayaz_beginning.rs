use crate::ayaz_clock::AyazClock;
use crate::ayaz_holding::AyazHold;
use crate::ayaz_memory::AyazMemory;
use crate::ayaz_post::AyazLetterbox;
use crate::{AyazRuntime, AyazTree};
use ayaz_analyzer::AyazModel;
use ayaz_lexer::AyazVocabulary;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// How a runtime comes into the world.
impl AyazRuntime {
    /// Begins with an empty notebook. Many runtimes may share one project: whoever makes a second
    /// one of the same uses `twin`.
    pub fn new(model: Arc<AyazModel>, vocabulary: Arc<AyazVocabulary>) -> Self {
        let tree = Arc::new(AyazTree::new(&model));
        Self::with_tree(model, vocabulary, tree)
    }

    /// Another one with the same scripts and the same workers, and an empty notebook of its own.
    pub fn twin(&self) -> Self {
        let (model, words) = (self.model.clone(), self.vocabulary.clone());
        let workers = self.workers.clone();
        Self { workers, ..Self::with_tree(model, words, self.tree.clone()) }
    }

    /// Puts everything in its place.
    fn with_tree(
        model: Arc<AyazModel>,
        vocabulary: Arc<AyazVocabulary>,
        tree: Arc<AyazTree>,
    ) -> Self {
        Self {
            was_so: HashSet::new(),
            busy: HashSet::new(),
            newcomers: Vec::new(),
            model,
            vocabulary,
            tree,
            workers: HashMap::new(),
            memory: AyazMemory::default(),
            values: RefCell::default(),
            clock: AyazClock::default(),
            runs: BTreeMap::new(),
            next_run: 0,
            running: HashMap::new(),
            awaiting: BTreeSet::new(),
            until: HashMap::new(),
            breathing: Vec::new(),
            newly_waiting: Vec::new(),
            wakes: HashMap::new(),
            open: Vec::new(),
            underway: HashMap::new(),
            next_ticket: 0,
            events: VecDeque::new(),
            happened: None,
            changed: HashSet::new(),
            looks_at_all: false,
            missed: HashSet::new(),
            is_started: false,
            is_stopped: false,
            is_settling: false,
            hold: AyazHold::default(),
            has_moved: false,
            post: AyazLetterbox::default(),
            listener: None,
            watcher: None,
        }
    }
}
