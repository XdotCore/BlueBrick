use std::collections::{HashMap, HashSet, hash_map::Entry};

pub struct HookManager {
    hooks: HashMap<usize, HookTable>,
}

impl HookManager {
    pub fn new() -> Self {
        Self {
            hooks: HashMap::new(),
        }
    }

    fn add_hook(&mut self, original: usize, original_name: String, hook: usize) -> Option<String> {
        let hooks = self.hooks.entry(original).or_insert_with(|| HookTable::new(original_name.clone()));
        hooks.postfixes.insert(hook);

        if hooks.original_name == original_name {
            None
        } else {
            Some(hooks.original_name.clone())
        }
    }

    fn remove_hook(&mut self, original: usize, original_name: String, hook: usize) {
        if let Entry::Occupied(mut entry) = self.hooks.entry(original) {
            let hooks = entry.get_mut();
            hooks.postfixes.remove(&hook);

            if hooks.original_name != original_name {
                return Some(hooks.original_name.clone())
            }
        }
        None
    }

    fn get_hooks(&self, original: usize) -> Vec<usize> {
        match self.hooks.get(&original) {
            Some(hooks) => hooks.postfixes.iter().copied().collect(),
            _ => Vec::new(),
        }
    }
}

struct HookTable {
    original_name: String,
    prefixes: HashSet<usize>,
    postfixes: HashSet<usize>,
}

impl HookTable {
    fn new(original_name: String) -> Self {
        Self {
            original_name,
            prefixes: HashSet::new(),
            postfixes: HashSet::new(),
        }
        original_name.chars()
    }
}

enum HookVariant {
    
}

#[repr(C)]
struct Hook {
    callback: usize,

}
