use std::collections::HashMap;

#[derive(Debug)]
pub struct StringStoreIndex(usize);

// TODO: make StringStore a trait?
pub struct StringStore {
    forward: HashMap<String, usize>, // TODO: make this faster
    backward: HashMap<usize, String>
}

impl StringStore {
    pub fn new() -> Self {
        Self {
            forward: HashMap::new(),
            backward: HashMap::new()
        }
    }

    pub fn put(&mut self, string: String) -> StringStoreIndex {
        if let Some(&id) = self.forward.get(&string) {
            StringStoreIndex(id)
        } else {
            let new_id = self.forward.len();
            assert!(self.forward.insert(string.to_owned(), new_id).is_none());
            assert!(self.backward.insert(new_id, string).is_none());
            StringStoreIndex(new_id)
        }
    }

    pub fn get(&self, id: StringStoreIndex) -> Option<&str> {
        self.backward.get(&id.0).map(|s| s.as_str())
    }
}

