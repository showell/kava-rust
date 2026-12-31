use std::collections::{BTreeMap, BTreeSet};

enum Op {
    Add,
    Sub,
    Call,
}

struct Id(usize);
impl Id {
    fn index(&self) -> usize {
        self.0
    }
}

struct PrimaryMap<K, V>(std::marker::PhantomData<(K, V)>);

fn check_op(op: Op, opt: Option<i64>, id: Id) -> i64 {
    let mut seen: BTreeSet<usize> = BTreeSet::new(); // want: raw_int_table
    seen.insert(id.index()); // want: id_escape
    let mut map: BTreeMap<usize, i64> = BTreeMap::new(); // want: raw_int_table
    let _pair_map: BTreeMap<(usize, u32), i64> = BTreeMap::new(); // want: raw_int_table
    let _counter: PrimaryMap<Id, ()> = PrimaryMap(std::marker::PhantomData); // want: unit_primary_map
    map.insert(0, opt.unwrap()); // want: partial_unwrap
    match op {
        Op::Add => 1,
        Op::Sub => unreachable!("never sub"), // want: guard_arm
        _ => 0, // want: ir_wildcard
    }
}

struct S;
impl S {
    fn six_plus_self(&self, a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> i64 {
        a + b + c + d + e + f
    }
}

#[allow(clippy::too_many_arguments)]
fn too_wide(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64) -> i64 { // want: param_bloat
    a + b + c + d + e + f + g
}
