use std::collections::HashMap;

use crate::id::Id;

/// An entry of a [`Table`]: something with an official id and a unique name.
pub trait Entry: Sized {
    /// Table kind, for messages (`"weapon"`).
    const KIND: &'static str;
    /// The entry's official id.
    fn id(&self) -> Id<Self>;
    /// The entry's name (unique within its table).
    fn name(&self) -> &str;
}

/// A table of entries indexed by official id.
///
/// Official ids are small and dense enough to index a vector directly, so lookups are a bounds
/// check and a load; absent ids are `None` slots.
#[derive(Clone, Debug)]
pub struct Table<V> {
    slots: Vec<Option<V>>,
    len: usize,
    by_name: HashMap<String, Id<V>>,
}

impl<V> Default for Table<V> {
    fn default() -> Self {
        Table {
            slots: Vec::new(),
            len: 0,
            by_name: HashMap::new(),
        }
    }
}

impl<V: Entry> Table<V> {
    /// Builds a table; later entries with an already used id replace earlier ones.
    pub fn from_entries(entries: impl IntoIterator<Item = V>) -> Self {
        let mut table = Table::default();
        for entry in entries {
            table.insert(entry);
        }
        table
    }

    fn insert(&mut self, entry: V) {
        let index = entry.id().index();
        if index >= self.slots.len() {
            self.slots.resize_with(index + 1, || None);
        }
        if self.slots[index].is_none() {
            self.len += 1;
        }
        self.by_name.insert(entry.name().to_owned(), entry.id());
        self.slots[index] = Some(entry);
    }

    /// The entry with this id.
    pub fn get(&self, id: Id<V>) -> Option<&V> {
        self.slots.get(id.index()).and_then(Option::as_ref)
    }

    /// The entry with this name.
    pub fn by_name(&self, name: &str) -> Option<&V> {
        self.by_name.get(name).and_then(|&id| self.get(id))
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the table is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Entries in increasing id order.
    pub fn iter(&self) -> impl Iterator<Item = &V> + '_ {
        self.slots.iter().filter_map(Option::as_ref)
    }

    /// Ids in increasing order.
    pub fn ids(&self) -> impl Iterator<Item = Id<V>> + '_ {
        self.iter().map(Entry::id)
    }
}

impl<V: Entry> std::ops::Index<Id<V>> for Table<V> {
    type Output = V;
    fn index(&self, id: Id<V>) -> &V {
        self.get(id)
            .unwrap_or_else(|| panic!("no {} with id {id}", V::KIND))
    }
}
