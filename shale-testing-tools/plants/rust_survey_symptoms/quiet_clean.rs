use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd)]
struct FuncId(u32);
impl FuncId {
    fn index(self) -> usize {
        self.0 as usize
    }
}

fn clean_fn(tag: u8, id: FuncId, table: &[i64], out: &mut String) -> u32 {
    writeln!(out, "val={}", table[id.index()]).expect("write");
    let count = u32::try_from(id.index()).expect("fits u32");
    let mapped: BTreeMap<FuncId, u32> = BTreeMap::new();
    let _ = mapped;
    match tag {
        0 => count,
        1 => count + 1,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tests_are_skipped_by_default() {
        let mut s = String::new();
        let x: Option<i64> = Some(1);
        let _ = x.unwrap();
        let _ = clean_fn(0, FuncId(0), &[1], &mut s);
    }
}
