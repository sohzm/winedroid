use std::collections::HashMap;

use crate::dex_interpreter::DexValue;

use super::ObjectMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuntimeSubList {
    pub(crate) parent_key: String,
    pub(crate) from_index: usize,
    pub(crate) to_index: usize,
}

pub(crate) struct CollectionState {
    pub(crate) map_entries: ObjectMap<crate::fxhash::FxHashMap<String, (DexValue, DexValue)>>,
    pub(crate) map_entry_objects: HashMap<String, (DexValue, DexValue)>,
    pub(crate) list_entries: ObjectMap<Vec<DexValue>>,
    pub(crate) list_sub_lists: ObjectMap<RuntimeSubList>,
    pub(crate) tree_set_comparators: HashMap<String, DexValue>,
    pub(crate) iterator_entries: HashMap<String, Vec<DexValue>>,
    pub(crate) iterator_positions: HashMap<String, usize>,
    pub(crate) iterator_sources: HashMap<String, String>,
    pub(crate) iterator_last_returned_indices: HashMap<String, usize>,
    pub(crate) sparse_array_entries: ObjectMap<Vec<(i32, DexValue)>>,
    pub(crate) json_entries: HashMap<(String, String), DexValue>,
    pub(crate) bundle_entries: HashMap<(String, String), DexValue>,
    pub(crate) content_values_entries: HashMap<(String, String), DexValue>,
    pub(crate) random_seeds: HashMap<String, i64>,
    pub(crate) atomic_boolean_values: ObjectMap<i32>,
    pub(crate) atomic_integer_values: ObjectMap<i32>,
    pub(crate) atomic_reference_values: ObjectMap<DexValue>,
    pub(crate) weak_reference_values: ObjectMap<DexValue>,
}

impl CollectionState {
    pub(crate) fn new() -> Self {
        Self {
            map_entries: ObjectMap::default(),
            map_entry_objects: HashMap::new(),
            list_entries: ObjectMap::default(),
            list_sub_lists: ObjectMap::default(),
            tree_set_comparators: HashMap::new(),
            iterator_entries: HashMap::new(),
            iterator_positions: HashMap::new(),
            iterator_sources: HashMap::new(),
            iterator_last_returned_indices: HashMap::new(),
            sparse_array_entries: ObjectMap::default(),
            json_entries: HashMap::new(),
            bundle_entries: HashMap::new(),
            content_values_entries: HashMap::new(),
            random_seeds: HashMap::new(),
            atomic_boolean_values: ObjectMap::default(),
            atomic_integer_values: ObjectMap::default(),
            atomic_reference_values: ObjectMap::default(),
            weak_reference_values: ObjectMap::default(),
        }
    }
}
