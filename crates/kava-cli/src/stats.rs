use std::io::{self, Write};

use kava_check::{CheckedProgram, ParamSlot, ValueType};
use kava_vocab::{Id, IntegerType, ScalarType};
use kava_wasm::WasmStats;

fn scalar_counts(
    ty: ValueType,
    rec_counts: &[[usize; 6]],
    enum_counts: &[[usize; 6]],
) -> [usize; 6] {
    let mut out = [0usize; 6];
    match ty {
        ValueType::Scalar(s) => out[s.bucket_index()] = 1,
        ValueType::Bool => out[ScalarType::Int(IntegerType::U8).bucket_index()] = 1,
        ValueType::String => out[ScalarType::Int(IntegerType::U64).bucket_index()] = 1,
        ValueType::Record(id) => out = rec_counts[id.index()],
        ValueType::Enum(id) => out = enum_counts[id.index()],
    }
    out
}

fn leaf_count(ty: ValueType, rec_leaves: &[usize], enum_leaves: &[usize]) -> usize {
    match ty {
        ValueType::Scalar(_) | ValueType::Bool | ValueType::String => 1,
        ValueType::Record(id) => rec_leaves[id.index()],
        ValueType::Enum(id) => enum_leaves[id.index()],
    }
}

fn compute_aggregate_leaves(checked: &CheckedProgram) -> (Vec<usize>, Vec<usize>) {
    let mut rec_counts = vec![[0usize; 6]; checked.records.len()];
    let mut enum_counts = vec![[0usize; 6]; checked.enums.len()];

    // Iterate to fixpoint (records and enums can reference each other in any order).
    let max_rounds = checked.records.len() + checked.enums.len() + 1;
    for _ in 0..max_rounds {
        let mut changed = false;
        for (i, rec) in checked.records.iter().enumerate() {
            let mut sum = [0usize; 6];
            for f in &rec.fields {
                let c = scalar_counts(f.ty, &rec_counts, &enum_counts);
                for b in 0..6 {
                    sum[b] += c[b];
                }
            }
            if sum != rec_counts[i] {
                rec_counts[i] = sum;
                changed = true;
            }
        }
        for (i, en) in checked.enums.iter().enumerate() {
            let mut max_c = [0usize; 6];
            for v in &en.variants {
                let mut v_sum = [0usize; 6];
                for &fty in &v.fields {
                    let c = scalar_counts(fty, &rec_counts, &enum_counts);
                    for b in 0..6 {
                        v_sum[b] += c[b];
                    }
                }
                for b in 0..6 {
                    if v_sum[b] > max_c[b] {
                        max_c[b] = v_sum[b];
                    }
                }
            }
            max_c[ScalarType::Int(IntegerType::U8).bucket_index()] += 1; // tag
            if max_c != enum_counts[i] {
                enum_counts[i] = max_c;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }

    let rec_leaves = rec_counts.iter().map(|c| c.iter().sum()).collect();
    let enum_leaves = enum_counts.iter().map(|c| c.iter().sum()).collect();
    (rec_leaves, enum_leaves)
}

const BUCKET_BOUNDS: [(usize, usize, &str); 7] = [
    (1, 4, "1..=4"),
    (5, 8, "5..=8"),
    (9, 16, "9..=16"),
    (17, 32, "17..=32"),
    (33, 64, "33..=64"),
    (65, 128, "65..=128"),
    (129, 256, "129..=256"),
];

fn bucket_idx(n: usize) -> usize {
    for (i, &(_, hi, _)) in BUCKET_BOUNDS.iter().enumerate() {
        if n <= hi {
            return i;
        }
    }
    BUCKET_BOUNDS.len() - 1
}

pub(crate) fn print_wasm_stats(
    checked: &CheckedProgram,
    func_names: &[String],
    stats: &WasmStats,
) {
    let mut err = io::stderr().lock();
    let user_code_bytes: usize = stats.funcs.iter().map(|f| f.body_bytes).sum();
    let total_ssa: usize =
        stats.start_ssa_values + stats.funcs.iter().map(|f| f.ssa_values).sum::<usize>();
    let total_locals: usize =
        stats.start_wasm_locals + stats.funcs.iter().map(|f| f.wasm_locals).sum::<usize>();
    let max_locals = stats
        .funcs
        .iter()
        .map(|f| f.params + f.wasm_locals)
        .chain(std::iter::once(stats.start_wasm_locals))
        .max()
        .unwrap_or(0);
    let max_params = stats.funcs.iter().map(|f| f.params).max().unwrap_or(0);
    let max_returns = stats.funcs.iter().map(|f| f.returns).max().unwrap_or(0);

    let _ = writeln!(err, "=== kava-rust wasm --stats ===");
    let _ = writeln!(
        err,
        "total={} B ({:.1} KB) | type={} B, func={} B, global={} B, code={} B (user={} B, runtime={} B, _start={} B), data={} B",
        stats.total_bytes,
        stats.total_bytes as f64 / 1024.0,
        stats.type_bytes,
        stats.func_bytes,
        stats.global_bytes,
        stats.code_bytes,
        user_code_bytes,
        stats.runtime_code_bytes,
        stats.start_bytes,
        stats.data_bytes,
    );
    let _ = writeln!(
        err,
        "funcs={} | total_ssa_values={} -> declared_wasm_locals={} (max_params_plus_locals={}, max_params={}, max_returns={})",
        stats.funcs.len(),
        total_ssa,
        total_locals,
        max_locals,
        max_params,
        max_returns,
    );

    let mut ranked: Vec<&kava_wasm::FuncWasmStats> = stats.funcs.iter().collect();
    ranked.sort_by(|a, b| b.body_bytes.cmp(&a.body_bytes));
    let _ = writeln!(err, "\nTop 20 Wasm functions by body_bytes:");
    let _ = writeln!(
        err,
        "  {:>7} {:>6} {:>6} {:>6} {:>7} {:>7}  name",
        "bytes", "params", "rets", "lvars", "ssa", "wlocs"
    );
    for f in ranked.iter().take(20) {
        let name = func_names
            .get(f.index)
            .map(String::as_str)
            .unwrap_or("<unnamed>");
        let _ = writeln!(
            err,
            "  {:>7} {:>6} {:>6} {:>6} {:>7} {:>7}  {}",
            f.body_bytes, f.params, f.returns, f.local_vars, f.ssa_values, f.wasm_locals, name
        );
    }

    let (rec_leaves, enum_leaves) = compute_aggregate_leaves(checked);
    let mut agg_list: Vec<(&str, &str, usize)> = Vec::new();
    for (r, &n) in checked.records.iter().zip(&rec_leaves) {
        agg_list.push(("record", r.name.as_str(), n));
    }
    for (e, &n) in checked.enums.iter().zip(&enum_leaves) {
        if e.has_payload() {
            agg_list.push(("enum", e.name.as_str(), n));
        }
    }
    agg_list.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(b.1)));

    let _ = writeln!(err, "\nTop 25 aggregates (records + payload enums) by leaf count:");
    for (kind, name, n) in agg_list.iter().take(25) {
        let _ = writeln!(err, "  {:>4} leaves  {:6} {}", n, kind, name);
    }

    let mut type_bins = [0usize; 7];
    for &(_, _, n) in &agg_list {
        type_bins[bucket_idx(n)] += 1;
    }
    let mut param_bins = [0usize; 7];
    let mut ret_bins = [0usize; 7];
    let mut arr_decl_bins = [0usize; 7];
    let mut arr_param_bins = [0usize; 7];
    let mut all_param_leaves = Vec::new();
    let mut all_ret_leaves = Vec::new();
    let mut all_arr_decl_leaves = Vec::new();
    let mut all_arr_param_leaves = Vec::new();

    for f in &checked.funcs {
        for &p in &f.params {
            match p {
                ParamSlot::Scalar(lid) => {
                    let n = leaf_count(f.local_types[lid.index()], &rec_leaves, &enum_leaves);
                    if n > 1 {
                        param_bins[bucket_idx(n)] += 1;
                        all_param_leaves.push(n);
                    }
                }
                ParamSlot::Array(aid) => {
                    let n = leaf_count(f.array_param_types[aid.index()], &rec_leaves, &enum_leaves);
                    if n > 1 {
                        arr_param_bins[bucket_idx(n)] += 1;
                        all_arr_param_leaves.push(n);
                    }
                }
            }
        }
        if let Some(rty) = f.ret_ty {
            let n = leaf_count(rty, &rec_leaves, &enum_leaves);
            if n > 1 {
                ret_bins[bucket_idx(n)] += 1;
                all_ret_leaves.push(n);
            }
        }
    }
    for &aty in &checked.array_elem_types {
        let n = leaf_count(aty, &rec_leaves, &enum_leaves);
        if n > 1 {
            arr_decl_bins[bucket_idx(n)] += 1;
            all_arr_decl_leaves.push(n);
        }
    }

    let _ = writeln!(err, "\nAggregate leaf histogram (multi-leaf only for params/rets/arrays):");
    let _ = writeln!(
        err,
        "  {:>9} {:>6} {:>7} {:>6} {:>9} {:>10}",
        "leaves", "types", "params", "rets", "arr_decls", "arr_params"
    );
    for (i, &(_, _, label)) in BUCKET_BOUNDS.iter().enumerate() {
        let _ = writeln!(
            err,
            "  {:>9} {:>6} {:>7} {:>6} {:>9} {:>10}",
            label,
            type_bins[i],
            param_bins[i],
            ret_bins[i],
            arr_decl_bins[i],
            arr_param_bins[i]
        );
    }

    let _ = writeln!(err, "\nCandidate Slot(N) thresholds (aggregates with leaves > K):");
    for k in [8usize, 12, 16, 24, 32] {
        let t_over = agg_list.iter().filter(|x| x.2 > k).count();
        let p_over = all_param_leaves.iter().filter(|&&n| n > k).count();
        let p_leaves: usize = all_param_leaves.iter().filter(|&&n| n > k).sum();
        let r_over = all_ret_leaves.iter().filter(|&&n| n > k).count();
        let r_leaves: usize = all_ret_leaves.iter().filter(|&&n| n > k).sum();
        let a_over = all_arr_decl_leaves.iter().filter(|&&n| n > k).count();
        let a_cols: usize = all_arr_decl_leaves.iter().filter(|&&n| n > k).sum();
        let ap_over = all_arr_param_leaves.iter().filter(|&&n| n > k).count();
        let ap_cols: usize = all_arr_param_leaves.iter().filter(|&&n| n > k).sum();
        let _ = writeln!(
            err,
            "  K={:>2}: {} types | {} params ({} leaves->ptrs) | {} rets ({} leaves->sret) | {} arr_decls ({} cols) | {} arr_params ({} handles)",
            k, t_over, p_over, p_leaves, r_over, r_leaves, a_over, a_cols, ap_over, ap_cols
        );
    }
}
