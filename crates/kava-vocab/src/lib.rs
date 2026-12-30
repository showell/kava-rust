#![deny(dead_code, unused, unreachable_patterns)]

use std::marker::PhantomData;

pub trait Id: Copy + Eq {
    fn from_index(index: usize) -> Self;
    fn index(self) -> usize;
}

#[derive(Clone, Eq, PartialEq, Debug)]
pub struct PrimaryMap<K, V> {
    items: Vec<V>,
    _key: PhantomData<fn() -> K>,
}

impl<K: Id, V> PrimaryMap<K, V> {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            _key: PhantomData,
        }
    }

    pub fn push(&mut self, value: V) -> K {
        let id = K::from_index(self.items.len());
        self.items.push(value);
        id
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<K: Id, V> Default for PrimaryMap<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

pub const DEPTH_LIMIT: u32 = 1000;
pub const FAILURE_STATUS: i32 = 1;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Trap {
    I64Overflow,
    CallTooDeep,
}

impl Trap {
    pub fn text(self) -> &'static str {
        match self {
            Trap::I64Overflow => "kava: i64 overflow\n",
            Trap::CallTooDeep => "kava: call stack too deep\n",
        }
    }

    pub fn status(self) -> i32 {
        match self {
            Trap::I64Overflow | Trap::CallTooDeep => FAILURE_STATUS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Copy, Clone, Eq, PartialEq, Debug)]
    struct TestId(u32);

    impl Id for TestId {
        fn from_index(index: usize) -> Self {
            Self(u32::try_from(index).expect("id fits in u32"))
        }

        fn index(self) -> usize {
            self.0 as usize
        }
    }

    #[test]
    fn primary_map_mints_dense_ids() {
        let mut map: PrimaryMap<TestId, &str> = PrimaryMap::new();
        assert!(map.is_empty());
        let a = map.push("a");
        let b = map.push("b");
        assert_eq!(a.index(), 0);
        assert_eq!(b.index(), 1);
        assert_eq!(map.len(), 2);
        assert!(!map.is_empty());
    }
}
