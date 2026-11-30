use crate::dex_interpreter::{DexExecutionResult, DexValue};
use crate::error::Result;
use crate::framework::{
    FrameworkCall, FrameworkClassSpec, FrameworkNewInstanceKind, MethodSpec, ACC_ABSTRACT,
    ACC_INTERFACE, ACC_PUBLIC,
};

const ITERATOR_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "hasNext",
        proto: "()Z",
        handler: iterator_has_next,
    },
    MethodSpec {
        name: "next",
        proto: "()Ljava/lang/Object;",
        handler: iterator_next,
    },
    MethodSpec {
        name: "remove",
        proto: "()V",
        handler: iterator_remove,
    },
];

const LIST_ITERATOR_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "hasNext",
        proto: "()Z",
        handler: iterator_has_next,
    },
    MethodSpec {
        name: "next",
        proto: "()Ljava/lang/Object;",
        handler: iterator_next,
    },
    MethodSpec {
        name: "hasPrevious",
        proto: "()Z",
        handler: iterator_has_previous,
    },
    MethodSpec {
        name: "previous",
        proto: "()Ljava/lang/Object;",
        handler: iterator_previous,
    },
    MethodSpec {
        name: "remove",
        proto: "()V",
        handler: iterator_remove,
    },
];

const COLLECTION_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_add,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: collection_is_empty,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: list_size,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: collection_iterator,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "removeAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: collection_remove_all,
    },
    MethodSpec {
        name: "retainAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: collection_retain_all,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const ABSTRACT_COLLECTION_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_add,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: collection_is_empty,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: list_size,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: collection_iterator,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const LIST_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: list_or_snapshot_iterator,
    },
    MethodSpec {
        name: "listIterator",
        proto: "(I)Ljava/util/ListIterator;",
        handler: list_iterator_at,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: list_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: list_is_empty,
    },
    MethodSpec {
        name: "get",
        proto: "(I)Ljava/lang/Object;",
        handler: list_get,
    },
    MethodSpec {
        name: "set",
        proto: "(ILjava/lang/Object;)Ljava/lang/Object;",
        handler: list_set,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_add,
    },
    MethodSpec {
        name: "add",
        proto: "(ILjava/lang/Object;)V",
        handler: list_add_at,
    },
    MethodSpec {
        name: "subList",
        proto: "(II)Ljava/util/List;",
        handler: list_sub_list,
    },
    MethodSpec {
        name: "indexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_index_of,
    },
    MethodSpec {
        name: "lastIndexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_last_index_of,
    },
    MethodSpec {
        name: "remove",
        proto: "(I)Ljava/lang/Object;",
        handler: list_remove_at,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "retainAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: collection_retain_all,
    },
];

const ABSTRACT_LIST_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: list_or_snapshot_iterator,
    },
    MethodSpec {
        name: "set",
        proto: "(ILjava/lang/Object;)Ljava/lang/Object;",
        handler: list_set,
    },
    MethodSpec {
        name: "subList",
        proto: "(II)Ljava/util/List;",
        handler: list_sub_list,
    },
    MethodSpec {
        name: "indexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_index_of,
    },
    MethodSpec {
        name: "lastIndexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_last_index_of,
    },
];

const ARRAY_LIST_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_empty_list,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: init_empty_list,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Collection;)V",
        handler: init_array_list_from_collection,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_add,
    },
    MethodSpec {
        name: "add",
        proto: "(ILjava/lang/Object;)V",
        handler: list_add_at,
    },
    MethodSpec {
        name: "get",
        proto: "(I)Ljava/lang/Object;",
        handler: list_get,
    },
    MethodSpec {
        name: "set",
        proto: "(ILjava/lang/Object;)Ljava/lang/Object;",
        handler: list_set,
    },
    MethodSpec {
        name: "remove",
        proto: "(I)Ljava/lang/Object;",
        handler: list_remove_at,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: concrete_list_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: concrete_list_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "indexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_index_of,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: list_iterator,
    },
    MethodSpec {
        name: "listIterator",
        proto: "(I)Ljava/util/ListIterator;",
        handler: list_iterator_at,
    },
    MethodSpec {
        name: "subList",
        proto: "(II)Ljava/util/List;",
        handler: list_sub_list,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const COPY_ON_WRITE_ARRAY_LIST_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_empty_list,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_add,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: concrete_list_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: concrete_list_is_empty,
    },
    MethodSpec {
        name: "indexOf",
        proto: "(Ljava/lang/Object;)I",
        handler: list_index_of,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: list_iterator,
    },
];

const SET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: set_iterator,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: set_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: set_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: set_add,
    },
    MethodSpec {
        name: "addAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: set_add_all,
    },
    MethodSpec {
        name: "retainAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: collection_retain_all,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const ABSTRACT_SET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const HASH_SET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_empty_set,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: init_empty_set_with_capacity,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: set_iterator,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: set_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: set_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: set_add,
    },
    MethodSpec {
        name: "addAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: set_add_all,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const TREE_SET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_tree_set,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Comparator;)V",
        handler: init_tree_set,
    },
    MethodSpec {
        name: "first",
        proto: "()Ljava/lang/Object;",
        handler: tree_set_first,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: set_iterator,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: set_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: set_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "addAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: set_add_all,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const COPY_ON_WRITE_ARRAY_SET_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_empty_set,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: set_iterator,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: set_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: set_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "remove",
        proto: "(Ljava/lang/Object;)Z",
        handler: collection_remove,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: list_clear,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: set_add,
    },
    MethodSpec {
        name: "addAll",
        proto: "(Ljava/util/Collection;)Z",
        handler: set_add_all,
    },
    MethodSpec {
        name: "toArray",
        proto: "([Ljava/lang/Object;)[Ljava/lang/Object;",
        handler: collection_to_array,
    },
];

const ARRAY_DEQUE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "offer",
        proto: "(Ljava/lang/Object;)Z",
        handler: array_deque_offer_last,
    },
    MethodSpec {
        name: "offerLast",
        proto: "(Ljava/lang/Object;)Z",
        handler: array_deque_offer_last,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: array_deque_offer_last,
    },
    MethodSpec {
        name: "addLast",
        proto: "(Ljava/lang/Object;)V",
        handler: array_deque_add_last,
    },
];

const PRIORITY_QUEUE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: init_priority_queue,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: init_priority_queue,
    },
    MethodSpec {
        name: "<init>",
        proto: "(ILjava/util/Comparator;)V",
        handler: init_priority_queue,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Collection;)V",
        handler: init_priority_queue,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: list_size,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: priority_queue_add,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: priority_queue_iterator,
    },
];

const QUEUE_METHODS: &[MethodSpec] = &[
    MethodSpec {
        name: "<init>",
        proto: "()V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(I)V",
        handler: void_noop,
    },
    MethodSpec {
        name: "<init>",
        proto: "(Ljava/util/Collection;)V",
        handler: queue_init,
    },
    MethodSpec {
        name: "remainingCapacity",
        proto: "()I",
        handler: queue_remaining_capacity,
    },
    MethodSpec {
        name: "add",
        proto: "(Ljava/lang/Object;)Z",
        handler: queue_offer_bool,
    },
    MethodSpec {
        name: "offer",
        proto: "(Ljava/lang/Object;)Z",
        handler: queue_offer_bool,
    },
    MethodSpec {
        name: "offer",
        proto: "(Ljava/lang/Object;JLjava/util/concurrent/TimeUnit;)Z",
        handler: queue_offer_bool,
    },
    MethodSpec {
        name: "addLast",
        proto: "(Ljava/lang/Object;)V",
        handler: queue_add_last_void,
    },
    MethodSpec {
        name: "offerLast",
        proto: "(Ljava/lang/Object;)Z",
        handler: queue_offer_bool,
    },
    MethodSpec {
        name: "addFirst",
        proto: "(Ljava/lang/Object;)V",
        handler: queue_add_first_void,
    },
    MethodSpec {
        name: "push",
        proto: "(Ljava/lang/Object;)V",
        handler: queue_add_first_void,
    },
    MethodSpec {
        name: "offerFirst",
        proto: "(Ljava/lang/Object;)Z",
        handler: queue_offer_first_bool,
    },
    MethodSpec {
        name: "put",
        proto: "(Ljava/lang/Object;)V",
        handler: queue_add_last_void,
    },
    MethodSpec {
        name: "poll",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "poll",
        proto: "(JLjava/util/concurrent/TimeUnit;)Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "pollFirst",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "take",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "remove",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "pop",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "removeFirst",
        proto: "()Ljava/lang/Object;",
        handler: queue_poll_value,
    },
    MethodSpec {
        name: "pollLast",
        proto: "()Ljava/lang/Object;",
        handler: queue_remove_last_value,
    },
    MethodSpec {
        name: "removeLast",
        proto: "()Ljava/lang/Object;",
        handler: queue_remove_last_value,
    },
    MethodSpec {
        name: "peek",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_value,
    },
    MethodSpec {
        name: "peekFirst",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_value,
    },
    MethodSpec {
        name: "element",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_value,
    },
    MethodSpec {
        name: "getFirst",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_value,
    },
    MethodSpec {
        name: "peekLast",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_last_value,
    },
    MethodSpec {
        name: "getLast",
        proto: "()Ljava/lang/Object;",
        handler: queue_peek_last_value,
    },
    MethodSpec {
        name: "clear",
        proto: "()V",
        handler: queue_clear,
    },
    MethodSpec {
        name: "size",
        proto: "()I",
        handler: list_size,
    },
    MethodSpec {
        name: "isEmpty",
        proto: "()Z",
        handler: list_is_empty,
    },
    MethodSpec {
        name: "contains",
        proto: "(Ljava/lang/Object;)Z",
        handler: list_contains,
    },
    MethodSpec {
        name: "iterator",
        proto: "()Ljava/util/Iterator;",
        handler: list_or_snapshot_iterator,
    },
    MethodSpec {
        name: "drainTo",
        proto: "(Ljava/util/Collection;)I",
        handler: queue_drain_to,
    },
    MethodSpec {
        name: "drainTo",
        proto: "(Ljava/util/Collection;I)I",
        handler: queue_drain_to,
    },
];

// cite: libcore RandomAccess.java#RandomAccess
// cite: libcore Iterator.java#Iterator
// cite: libcore ListIterator.java#ListIterator
// cite: libcore Collection.java#Collection
// cite: libcore AbstractCollection.java#AbstractCollection
// cite: libcore List.java#List
// cite: libcore AbstractList.java#AbstractList
// cite: libcore ArrayList.java#ArrayList
// cite: libcore Arrays.java#ArrayList
// cite: libcore CopyOnWriteArrayList.java#CopyOnWriteArrayList
// cite: libcore Set.java#Set
// cite: libcore AbstractSet.java#AbstractSet
// cite: libcore SortedSet.java#SortedSet
// cite: libcore NavigableSet.java#NavigableSet
// cite: libcore HashSet.java#HashSet
// cite: libcore LinkedHashSet.java#LinkedHashSet
// cite: libcore TreeSet.java#TreeSet
// cite: libcore CopyOnWriteArraySet.java#CopyOnWriteArraySet
// cite: libcore Queue.java#Queue
// cite: libcore AbstractQueue.java#AbstractQueue
// cite: libcore Deque.java#Deque
// cite: libcore ArrayDeque.java#ArrayDeque
// cite: libcore PriorityQueue.java#PriorityQueue
pub(crate) const CLASSES: &[FrameworkClassSpec] = &[
    FrameworkClassSpec {
        descriptor: "Ljava/util/RandomAccess;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Iterator;",
        superclass: None,
        interfaces: &[],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ITERATOR_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/ListIterator;",
        superclass: None,
        interfaces: &["Ljava/util/Iterator;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LIST_ITERATOR_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Collection;",
        superclass: None,
        interfaces: &["Ljava/lang/Iterable;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: COLLECTION_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractCollection;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &["Ljava/util/Collection;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ABSTRACT_COLLECTION_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/List;",
        superclass: None,
        interfaces: &["Ljava/util/Collection;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: LIST_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractList;",
        superclass: Some("Ljava/util/AbstractCollection;"),
        interfaces: &["Ljava/util/List;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ABSTRACT_LIST_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/ArrayList;",
        superclass: Some("Ljava/util/AbstractList;"),
        interfaces: &[
            "Ljava/util/List;",
            "Ljava/util/RandomAccess;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ARRAY_LIST_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Arrays$ArrayList;",
        superclass: Some("Ljava/util/AbstractList;"),
        interfaces: &[
            "Ljava/util/List;",
            "Ljava/util/RandomAccess;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/CopyOnWriteArrayList;",
        superclass: Some("Ljava/lang/Object;"),
        interfaces: &[
            "Ljava/util/List;",
            "Ljava/util/RandomAccess;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: COPY_ON_WRITE_ARRAY_LIST_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Set;",
        superclass: None,
        interfaces: &["Ljava/util/Collection;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractSet;",
        superclass: Some("Ljava/util/AbstractCollection;"),
        interfaces: &["Ljava/util/Set;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ABSTRACT_SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/SortedSet;",
        superclass: None,
        interfaces: &["Ljava/util/Set;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/NavigableSet;",
        superclass: None,
        interfaces: &["Ljava/util/SortedSet;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/HashSet;",
        superclass: Some("Ljava/util/AbstractSet;"),
        interfaces: &[
            "Ljava/util/Set;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: HASH_SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/LinkedHashSet;",
        superclass: Some("Ljava/util/HashSet;"),
        interfaces: &[
            "Ljava/util/Set;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: HASH_SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/TreeSet;",
        superclass: Some("Ljava/util/AbstractSet;"),
        interfaces: &[
            "Ljava/util/NavigableSet;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: TREE_SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/CopyOnWriteArraySet;",
        superclass: Some("Ljava/util/AbstractSet;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: COPY_ON_WRITE_ARRAY_SET_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Queue;",
        superclass: None,
        interfaces: &["Ljava/util/Collection;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractQueue;",
        superclass: Some("Ljava/util/AbstractCollection;"),
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/Deque;",
        superclass: None,
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/ArrayDeque;",
        superclass: Some("Ljava/util/AbstractCollection;"),
        interfaces: &[
            "Ljava/util/Deque;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: ARRAY_DEQUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/PriorityQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: PRIORITY_QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/AbstractSequentialList;",
        superclass: Some("Ljava/util/AbstractList;"),
        interfaces: &["Ljava/util/List;"],
        modifiers: ACC_PUBLIC | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: &[],
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/LinkedList;",
        superclass: Some("Ljava/util/AbstractSequentialList;"),
        interfaces: &[
            "Ljava/util/List;",
            "Ljava/util/Deque;",
            "Ljava/lang/Cloneable;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/ConcurrentLinkedQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &["Ljava/util/Queue;", "Ljava/io/Serializable;"],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/LinkedBlockingQueue;",
        superclass: Some("Ljava/util/AbstractQueue;"),
        interfaces: &[
            "Ljava/util/concurrent/BlockingQueue;",
            "Ljava/io/Serializable;",
        ],
        modifiers: ACC_PUBLIC,
        new_instance: Some(FrameworkNewInstanceKind::PublicZeroArgumentConstructor),
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
    FrameworkClassSpec {
        descriptor: "Ljava/util/concurrent/BlockingQueue;",
        superclass: None,
        interfaces: &["Ljava/util/Queue;"],
        modifiers: ACC_PUBLIC | ACC_INTERFACE | ACC_ABSTRACT,
        new_instance: None,
        enum_constants: &[],
        static_fields: &[],
        instance_fields: &[],
        methods: QUEUE_METHODS,
    },
];

fn void_noop(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(Some(DexExecutionResult::Void))
}

fn empty_iterator() -> DexValue {
    DexValue::Reference(std::rc::Rc::from("Ljava/util/Iterator;.empty"))
}

fn iterator_has_next(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .iterator_has_next(call.invocation())
        .map(DexExecutionResult::Int))
}

fn iterator_next(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .iterator_next(invocation)
        .map(DexExecutionResult::Value))
}

fn iterator_has_previous(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .iterator_has_previous(call.invocation())
        .map(DexExecutionResult::Int))
}

fn iterator_previous(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .iterator_previous(invocation)
        .map(DexExecutionResult::Value))
}

fn iterator_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().iterator_remove(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn collection_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().add_collection_value(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn collection_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .collection_is_empty(call.invocation())
        .map(DexExecutionResult::Int))
}

fn collection_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractList.java#iterator, Itr
    let Some(invocation) = call.invocation() else {
        return Ok(Some(DexExecutionResult::Value(empty_iterator())));
    };
    Ok(call
        .program()
        .collection_iterator(&invocation.arguments[0])
        .or_else(|| call.program().abstract_list_snapshot_iterator(invocation))
        .map(DexExecutionResult::Value))
}

fn collection_remove(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .remove_collection_value(invocation)
        .map(DexExecutionResult::Int))
}

fn collection_remove_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .remove_all_collection_values(invocation)
        .map(DexExecutionResult::Int))
}

fn collection_retain_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractCollection.java#retainAll
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .retain_all_collection_values(invocation)
        .map(DexExecutionResult::Int))
}

fn collection_to_array(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .array_list_to_array(invocation)
        .map(DexExecutionResult::Value))
}

fn init_empty_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().initialize_empty_list(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn init_array_list_from_collection(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call
        .program()
        .initialize_array_list_from_collection(invocation)
        .is_none()
    {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn list_or_snapshot_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractList.java#iterator, Itr
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_iterator(invocation)
        .or_else(|| call.program().abstract_list_snapshot_iterator(invocation))
        .map(DexExecutionResult::Value))
}

fn list_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_iterator(invocation)
        .map(DexExecutionResult::Value))
}

fn list_iterator_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_iterator_at(invocation)
        .map(DexExecutionResult::Value))
}

fn list_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .list_size(call.invocation())
        .map(DexExecutionResult::Int))
}

fn list_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .list_is_empty(call.invocation())
        .map(DexExecutionResult::Int))
}

fn concrete_list_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .concrete_list_size(call.invocation())
        .map(DexExecutionResult::Int))
}

fn concrete_list_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .concrete_list_is_empty(call.invocation())
        .map(DexExecutionResult::Int))
}

fn list_get(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .read_array_list_value(invocation)
        .map(DexExecutionResult::Value))
}

fn list_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .set_array_list_value(invocation)
        .map(DexExecutionResult::Value))
}

fn list_contains(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_contains(invocation)
        .map(DexExecutionResult::Int))
}

fn list_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().add_array_list_value(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Int(1)))
}

fn list_add_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().add_array_list_value_at(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn list_sub_list(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .array_list_sub_list(invocation)
        .map(DexExecutionResult::Value))
}

fn list_index_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_index_of(invocation)
        .map(DexExecutionResult::Int))
}

fn list_last_index_of(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractList.java#lastIndexOf
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .list_last_index_of(invocation)
        .map(DexExecutionResult::Int))
}

fn list_remove_at(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .remove_array_list_value(invocation)
        .map(DexExecutionResult::Value))
}

fn list_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    if call.program().clear_list(invocation).is_none() {
        return Ok(None);
    }
    Ok(Some(DexExecutionResult::Void))
}

fn init_empty_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.program().initialize_empty_set(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn init_empty_set_with_capacity(
    call: &mut FrameworkCall<'_>,
) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call
            .program()
            .initialize_empty_set_with_capacity(invocation)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn init_tree_set(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call.program().initialize_tree_set(invocation).is_none() {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn tree_set_first(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .tree_set_first(invocation)
        .map(DexExecutionResult::Value))
}

fn set_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .set_iterator(call.invocation())
        .map(DexExecutionResult::Value))
}

fn set_size(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .set_size(call.invocation())
        .map(DexExecutionResult::Int))
}

fn set_is_empty(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    Ok(call
        .program()
        .set_size(call.invocation())
        .map(|size| DexExecutionResult::Int(i32::from(size == 0))))
}

fn set_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .add_set_value(invocation)
        .map(DexExecutionResult::Int))
}

fn set_add_all(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .java_add_all_set_values(invocation, 0)
        .ok()
        .map(DexExecutionResult::Int))
}

fn array_deque_offer_last(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ArrayDeque.java#offer, offerLast, add, addLast
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(()) = call
        .program()
        .array_deque_add_last(invocation)
        .ok()
        .flatten()
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Int(1)))
}

fn array_deque_add_last(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore ArrayDeque.java#addLast
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    let Some(()) = call
        .program()
        .array_deque_add_last(invocation)
        .ok()
        .flatten()
    else {
        return Ok(None);
    };
    Ok(Some(DexExecutionResult::Void))
}

fn init_priority_queue(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    if let Some(invocation) = call.invocation() {
        if call
            .program()
            .initialize_priority_queue(invocation)
            .is_none()
        {
            return Ok(None);
        }
    }
    Ok(Some(DexExecutionResult::Void))
}

fn priority_queue_add(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .priority_queue_add(invocation)
        .map(DexExecutionResult::Int))
}

fn priority_queue_iterator(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    let Some(invocation) = call.invocation() else {
        return Ok(Some(DexExecutionResult::Value(empty_iterator())));
    };
    Ok(call
        .program()
        .collection_iterator(&invocation.arguments[0])
        .map(DexExecutionResult::Value))
}

fn queue_offer_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Queue.java#offer, add
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_offer_value(invocation)
        .map(DexExecutionResult::Int))
}

fn queue_add_last_void(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Deque.java#addLast, BlockingQueue.java#put
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_offer_value(invocation)
        .map(|_| DexExecutionResult::Void))
}

fn queue_add_first_void(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Deque.java#addFirst, push
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_add_first_value(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn queue_offer_first_bool(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Deque.java#offerFirst
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_add_first_value(invocation)
        .map(|()| DexExecutionResult::Int(1)))
}

fn queue_poll_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Queue.java#poll, remove, Deque.java#pollFirst, pop
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_poll_value(invocation)
        .map(DexExecutionResult::Value))
}

fn queue_peek_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Queue.java#peek, element, Deque.java#peekFirst, getFirst
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_peek_value(invocation)
        .map(DexExecutionResult::Value))
}

fn queue_remove_last_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Deque.java#removeLast, pollLast
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_remove_last_value(invocation)
        .map(DexExecutionResult::Value))
}

fn queue_peek_last_value(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Deque.java#peekLast, getLast
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_peek_last_value(invocation)
        .map(DexExecutionResult::Value))
}

fn queue_clear(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore Collection.java#clear
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .collection_clear_values(invocation)
        .map(|()| DexExecutionResult::Void))
}

fn queue_drain_to(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore BlockingQueue.java#drainTo
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_drain_to(invocation)
        .map(DexExecutionResult::Int))
}

fn queue_remaining_capacity(_call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore BlockingQueue.java#remainingCapacity
    Ok(Some(DexExecutionResult::Int(i32::MAX)))
}

fn queue_init(call: &mut FrameworkCall<'_>) -> Result<Option<DexExecutionResult>> {
    // cite: libcore AbstractCollection.java#AbstractCollection(Collection)
    let Some(invocation) = call.invocation() else {
        return Ok(None);
    };
    Ok(call
        .program()
        .queue_init_from_collection(invocation)
        .map(|()| DexExecutionResult::Void))
}
