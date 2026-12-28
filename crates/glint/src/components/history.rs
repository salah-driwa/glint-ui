//! Undo and redo for a value of your own.

/// Every version of a value, with a place to step back and forward.
///
/// ```ignore
/// let mut text = History::new(String::new());
/// text.push("hello".into());
/// text.undo();
/// assert_eq!(text.get(), "");
/// ```
#[derive(Clone, Debug)]
pub struct History<T> {
    past: Vec<T>,
    present: T,
    future: Vec<T>,
    limit: usize,
}

impl<T: PartialEq> History<T> {
    /// Start at `initial`, keeping up to 100 steps back.
    pub fn new(initial: T) -> Self {
        History {
            past: Vec::new(),
            present: initial,
            future: Vec::new(),
            limit: 100,
        }
    }

    /// The most steps back to keep.
    pub fn limit(mut self, limit: usize) -> Self {
        self.limit = limit;
        self.trim();
        self
    }

    /// The value as it is now.
    pub fn get(&self) -> &T {
        &self.present
    }

    /// Record a new value. The same value again records nothing; redo is forgotten.
    pub fn push(&mut self, value: T) {
        if value == self.present {
            return;
        }
        self.past.push(std::mem::replace(&mut self.present, value));
        self.future.clear();
        self.trim();
    }

    /// Step back. `false` when there is nothing earlier.
    pub fn undo(&mut self) -> bool {
        let Some(earlier) = self.past.pop() else {
            return false;
        };
        self.future.push(std::mem::replace(&mut self.present, earlier));
        true
    }

    /// Step forward again. `false` when nothing was undone.
    pub fn redo(&mut self) -> bool {
        let Some(later) = self.future.pop() else {
            return false;
        };
        self.past.push(std::mem::replace(&mut self.present, later));
        true
    }

    /// Whether `undo` would do anything.
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    /// Whether `redo` would do anything.
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// Start over at `value`, forgetting every step.
    pub fn reset(&mut self, value: T) {
        self.past.clear();
        self.future.clear();
        self.present = value;
    }

    fn trim(&mut self) {
        let extra = self.past.len().saturating_sub(self.limit);
        self.past.drain(..extra);
    }
}
