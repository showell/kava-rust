use std::collections::{BTreeMap, BTreeSet};

use kava_parse as parse;

const MATH_SOURCE: &str = include_str!("math.kava");
const PRIVATE_PREFIX: &str = "\0lib:";
const PUBLIC_VARS: &[&str] = &["PI"];
const PUBLIC_FUNCS: &[&str] = &[
    "abs", "min", "max", "sin", "cos", "tan", "atan", "atan2", "acos", "asin", "exp", "ln", "pow",
    "hypot",
];

pub(crate) fn is_public_name(name: &str) -> bool {
    PUBLIC_VARS.contains(&name) || PUBLIC_FUNCS.contains(&name)
}

pub(crate) fn is_private_mangled(name: &str) -> bool {
    name.starts_with(PRIVATE_PREFIX)
}

fn mangle_private(name: &str) -> String {
    if name.starts_with('_') {
        format!("{PRIVATE_PREFIX}{name}")
    } else {
        name.to_owned()
    }
}

fn rewrite_expr_names(expr: &mut parse::Expr, private_names: &BTreeSet<String>) {
    match expr {
        parse::Expr::Bool(_, _)
        | parse::Expr::Integer(_, _)
        | parse::Expr::F64(_, _)
        | parse::Expr::String(_, _) => {}
        parse::Expr::Negate(inner, _) | parse::Expr::Not(inner, _) => {
            rewrite_expr_names(inner, private_names)
        }
        parse::Expr::Name(name, _) => {
            if private_names.contains(name) {
                *name = mangle_private(name);
            }
        }
        parse::Expr::Binary { left, right, .. }
        | parse::Expr::Compare { left, right, .. }
        | parse::Expr::And { left, right, .. }
        | parse::Expr::Or { left, right, .. } => {
            rewrite_expr_names(left, private_names);
            rewrite_expr_names(right, private_names);
        }
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            rewrite_expr_names(cond, private_names);
            rewrite_expr_names(then_expr, private_names);
            rewrite_expr_names(else_expr, private_names);
        }
        parse::Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            rewrite_expr_names(cond, private_names);
            rewrite_expr_block_names(then_branch, private_names);
            rewrite_expr_block_names(else_branch, private_names);
        }
        parse::Expr::Call { name, args, .. } => {
            if private_names.contains(name) {
                *name = mangle_private(name);
            }
            for a in args {
                rewrite_expr_names(a, private_names);
            }
        }
        parse::Expr::Index {
            module,
            array,
            index,
            ..
        } => {
            if module.is_none() && private_names.contains(array) {
                *array = mangle_private(array);
            }
            rewrite_expr_names(index, private_names);
        }
        parse::Expr::Field { base, .. } => {
            rewrite_expr_names(base, private_names);
        }
        parse::Expr::VariantCall { args, .. } => {
            for a in args {
                rewrite_expr_names(a, private_names);
            }
        }
        parse::Expr::RecordLit { base, fields, .. }
        | parse::Expr::AffineLit { base, fields, .. } => {
            if let Some(b) = base {
                rewrite_expr_names(b, private_names);
            }
            for (_, _, val) in fields {
                rewrite_expr_names(val, private_names);
            }
        }
        parse::Expr::MethodCall { receiver, args, .. } => {
            rewrite_expr_names(receiver, private_names);
            for a in args {
                rewrite_expr_names(a, private_names);
            }
        }
        parse::Expr::Match {
            scrutinee, arms, ..
        } => {
            rewrite_expr_names(scrutinee, private_names);
            for arm in arms {
                rewrite_expr_block_names(&mut arm.value, private_names);
            }
        }
    }
}

fn rewrite_expr_block_names(block: &mut parse::ExprBlock, private_names: &BTreeSet<String>) {
    for b in &mut block.binds {
        rewrite_expr_names(&mut b.value, private_names);
    }
    rewrite_expr_names(&mut block.tail, private_names);
}

fn rewrite_stmt_names(stmt: &mut parse::Stmt, private_names: &BTreeSet<String>) {
    match stmt {
        parse::Stmt::Const { value, .. }
        | parse::Stmt::Let { value, .. }
        | parse::Stmt::Print { value, .. } => rewrite_expr_names(value, private_names),
        parse::Stmt::Assign { name, value, .. } => {
            if private_names.contains(name) {
                *name = mangle_private(name);
            }
            rewrite_expr_names(value, private_names);
        }
        parse::Stmt::ConstArray { elements, .. } => {
            for e in elements {
                rewrite_expr_names(e, private_names);
            }
        }
        parse::Stmt::StoreIndex {
            array,
            index,
            value,
            ..
        } => {
            if private_names.contains(array) {
                *array = mangle_private(array);
            }
            rewrite_expr_names(index, private_names);
            rewrite_expr_names(value, private_names);
        }
        parse::Stmt::While { cond, body, .. } => {
            rewrite_expr_names(cond, private_names);
            for s in body {
                rewrite_stmt_names(s, private_names);
            }
        }
        parse::Stmt::ForRange { lo, hi, body, .. } => {
            rewrite_expr_names(lo, private_names);
            rewrite_expr_names(hi, private_names);
            for s in body {
                rewrite_stmt_names(s, private_names);
            }
        }
        parse::Stmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => {
            rewrite_expr_names(cond, private_names);
            for s in then_body {
                rewrite_stmt_names(s, private_names);
            }
            for s in else_body {
                rewrite_stmt_names(s, private_names);
            }
        }
        parse::Stmt::Match {
            scrutinee, arms, ..
        } => {
            rewrite_expr_names(scrutinee, private_names);
            for arm in arms {
                for s in &mut arm.body {
                    rewrite_stmt_names(s, private_names);
                }
            }
        }
        parse::Stmt::Expect { left, right, .. } => {
            rewrite_expr_names(left, private_names);
            rewrite_expr_names(right, private_names);
        }
        parse::Stmt::Ensure { cond, msg, .. } => {
            rewrite_expr_names(cond, private_names);
            rewrite_expr_names(msg, private_names);
        }
        parse::Stmt::Return { value, .. } => {
            if let Some(v) = value {
                rewrite_expr_names(v, private_names);
            }
        }
        parse::Stmt::Break { .. } | parse::Stmt::Continue { .. } => {}
        parse::Stmt::CallStmt {
            module, name, args, ..
        } => {
            if module.is_none() && private_names.contains(name) {
                *name = mangle_private(name);
            }
            for a in args {
                rewrite_expr_names(a, private_names);
            }
        }
        parse::Stmt::MethodCallStmt { receiver, args, .. } => {
            rewrite_expr_names(receiver, private_names);
            for a in args {
                rewrite_expr_names(a, private_names);
            }
        }
    }
}

fn collect_expr_refs(expr: &parse::Expr, vars: &mut BTreeSet<String>, calls: &mut BTreeSet<String>) {
    match expr {
        parse::Expr::Bool(_, _)
        | parse::Expr::Integer(_, _)
        | parse::Expr::F64(_, _)
        | parse::Expr::String(_, _) => {}
        parse::Expr::Negate(inner, _) | parse::Expr::Not(inner, _) => {
            collect_expr_refs(inner, vars, calls)
        }
        parse::Expr::Name(name, _) => {
            vars.insert(name.clone());
        }
        parse::Expr::Binary { left, right, .. }
        | parse::Expr::Compare { left, right, .. }
        | parse::Expr::And { left, right, .. }
        | parse::Expr::Or { left, right, .. } => {
            collect_expr_refs(left, vars, calls);
            collect_expr_refs(right, vars, calls);
        }
        parse::Expr::Ternary {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            collect_expr_refs(cond, vars, calls);
            collect_expr_refs(then_expr, vars, calls);
            collect_expr_refs(else_expr, vars, calls);
        }
        parse::Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            collect_expr_refs(cond, vars, calls);
            collect_expr_block_refs(then_branch, vars, calls);
            collect_expr_block_refs(else_branch, vars, calls);
        }
        parse::Expr::Call { name, args, .. } => {
            calls.insert(name.clone());
            for a in args {
                collect_expr_refs(a, vars, calls);
            }
        }
        parse::Expr::Index {
            module,
            array,
            index,
            ..
        } => {
            if module.is_none() {
                vars.insert(array.clone());
            }
            collect_expr_refs(index, vars, calls);
        }
        parse::Expr::Field { base, .. } => {
            collect_expr_refs(base, vars, calls);
        }
        parse::Expr::VariantCall { args, .. } => {
            for a in args {
                collect_expr_refs(a, vars, calls);
            }
        }
        parse::Expr::RecordLit { base, fields, .. }
        | parse::Expr::AffineLit { base, fields, .. } => {
            if let Some(b) = base {
                collect_expr_refs(b, vars, calls);
            }
            for (_, _, val) in fields {
                collect_expr_refs(val, vars, calls);
            }
        }
        parse::Expr::MethodCall { receiver, args, .. } => {
            collect_expr_refs(receiver, vars, calls);
            for a in args {
                collect_expr_refs(a, vars, calls);
            }
        }
        parse::Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_refs(scrutinee, vars, calls);
            for arm in arms {
                collect_expr_block_refs(&arm.value, vars, calls);
            }
        }
    }
}

fn collect_expr_block_refs(
    block: &parse::ExprBlock,
    vars: &mut BTreeSet<String>,
    calls: &mut BTreeSet<String>,
) {
    for b in &block.binds {
        collect_expr_refs(&b.value, vars, calls);
    }
    collect_expr_refs(&block.tail, vars, calls);
}

fn collect_stmt_refs(stmt: &parse::Stmt, vars: &mut BTreeSet<String>, calls: &mut BTreeSet<String>) {
    match stmt {
        parse::Stmt::Const { value, .. }
        | parse::Stmt::Let { value, .. }
        | parse::Stmt::Print { value, .. } => collect_expr_refs(value, vars, calls),
        parse::Stmt::Assign { name, value, .. } => {
            vars.insert(name.clone());
            collect_expr_refs(value, vars, calls);
        }
        parse::Stmt::ConstArray { elements, .. } => {
            for e in elements {
                collect_expr_refs(e, vars, calls);
            }
        }
        parse::Stmt::StoreIndex {
            array,
            index,
            value,
            ..
        } => {
            vars.insert(array.clone());
            collect_expr_refs(index, vars, calls);
            collect_expr_refs(value, vars, calls);
        }
        parse::Stmt::While { cond, body, .. } => {
            collect_expr_refs(cond, vars, calls);
            for s in body {
                collect_stmt_refs(s, vars, calls);
            }
        }
        parse::Stmt::ForRange { lo, hi, body, .. } => {
            collect_expr_refs(lo, vars, calls);
            collect_expr_refs(hi, vars, calls);
            for s in body {
                collect_stmt_refs(s, vars, calls);
            }
        }
        parse::Stmt::If {
            cond,
            then_body,
            else_body,
            ..
        } => {
            collect_expr_refs(cond, vars, calls);
            for s in then_body {
                collect_stmt_refs(s, vars, calls);
            }
            for s in else_body {
                collect_stmt_refs(s, vars, calls);
            }
        }
        parse::Stmt::Match {
            scrutinee, arms, ..
        } => {
            collect_expr_refs(scrutinee, vars, calls);
            for arm in arms {
                for s in &arm.body {
                    collect_stmt_refs(s, vars, calls);
                }
            }
        }
        parse::Stmt::Expect { left, right, .. } => {
            collect_expr_refs(left, vars, calls);
            collect_expr_refs(right, vars, calls);
        }
        parse::Stmt::Ensure { cond, msg, .. } => {
            collect_expr_refs(cond, vars, calls);
            collect_expr_refs(msg, vars, calls);
        }
        parse::Stmt::Return { value, .. } => {
            if let Some(v) = value {
                collect_expr_refs(v, vars, calls);
            }
        }
        parse::Stmt::Break { .. } | parse::Stmt::Continue { .. } => {}
        parse::Stmt::CallStmt {
            module, name, args, ..
        } => {
            if module.is_none() {
                calls.insert(name.clone());
            }
            for a in args {
                collect_expr_refs(a, vars, calls);
            }
        }
        parse::Stmt::MethodCallStmt { receiver, args, .. } => {
            collect_expr_refs(receiver, vars, calls);
            for a in args {
                collect_expr_refs(a, vars, calls);
            }
        }
    }
}

/// Collects only the transitively referenced `const`s and `function`s from
/// `math.kava` across `programs`, mangling private `_`-prefixed library names
/// so they cannot collide with user identifiers. Returns `Some(math_program)`
/// when any math item is used, or `None` otherwise.
pub(crate) fn collect_used_math(programs: &[&parse::Program]) -> Option<parse::Program> {
    let mut user_vars = BTreeSet::new();
    let mut user_calls = BTreeSet::new();
    for program in programs {
        for item in &program.items {
            match item {
                parse::TopItem::Enum(_)
                | parse::TopItem::Record(_)
                | parse::TopItem::Space(_) => {}
                parse::TopItem::Stmt(s) => collect_stmt_refs(s, &mut user_vars, &mut user_calls),
                parse::TopItem::Func(f) => {
                    for s in &f.body {
                        collect_stmt_refs(s, &mut user_vars, &mut user_calls);
                    }
                }
                parse::TopItem::Methods(m) => {
                    for md in &m.methods {
                        for s in &md.body {
                            collect_stmt_refs(s, &mut user_vars, &mut user_calls);
                        }
                    }
                }
            }
        }
    }

    let needs_var = PUBLIC_VARS.iter().any(|&n| user_vars.contains(n));
    let needs_func = PUBLIC_FUNCS.iter().any(|&n| user_calls.contains(n));
    if !needs_var && !needs_func {
        return None;
    }

    let tokens = kava_lex::run(MATH_SOURCE.as_bytes()).expect("math.kava lexes cleanly");
    let mut lib = parse::run(&tokens).expect("math.kava parses cleanly");

    let mut private_names = BTreeSet::new();
    for item in &lib.items {
        match item {
            parse::TopItem::Stmt(parse::Stmt::Const { name, .. }) if name.starts_with('_') => {
                private_names.insert(name.clone());
            }
            parse::TopItem::Func(f) if f.name.starts_with('_') => {
                private_names.insert(f.name.clone());
            }
            parse::TopItem::Enum(_)
            | parse::TopItem::Record(_)
            | parse::TopItem::Methods(_)
            | parse::TopItem::Space(_)
            | parse::TopItem::Stmt(_)
            | parse::TopItem::Func(_) => {}
        }
    }
    for item in &mut lib.items {
        match item {
            parse::TopItem::Enum(_)
            | parse::TopItem::Record(_)
            | parse::TopItem::Methods(_)
            | parse::TopItem::Space(_) => {}
            parse::TopItem::Stmt(s) => {
                if let parse::Stmt::Const { name, .. } = s {
                    if private_names.contains(name) {
                        *name = mangle_private(name);
                    }
                }
                rewrite_stmt_names(s, &private_names);
            }
            parse::TopItem::Func(f) => {
                if private_names.contains(&f.name) {
                    f.name = mangle_private(&f.name);
                }
                for s in &mut f.body {
                    rewrite_stmt_names(s, &private_names);
                }
            }
        }
    }

    let mut const_index: BTreeMap<String, usize> = BTreeMap::new();
    let mut func_index: BTreeMap<String, usize> = BTreeMap::new();
    for (i, item) in lib.items.iter().enumerate() {
        match item {
            parse::TopItem::Stmt(parse::Stmt::Const { name, .. }) => {
                const_index.insert(name.clone(), i);
            }
            parse::TopItem::Func(f) => {
                func_index.insert(f.name.clone(), i);
            }
            parse::TopItem::Enum(_)
            | parse::TopItem::Record(_)
            | parse::TopItem::Methods(_)
            | parse::TopItem::Space(_)
            | parse::TopItem::Stmt(_) => {}
        }
    }

    let mut keep_items = vec![false; lib.items.len()];
    let mut work_vars: Vec<String> = PUBLIC_VARS
        .iter()
        .filter(|&&n| user_vars.contains(n))
        .map(|&n| n.to_owned())
        .collect();
    let mut work_funcs: Vec<String> = PUBLIC_FUNCS
        .iter()
        .filter(|&&n| user_calls.contains(n))
        .map(|&n| n.to_owned())
        .collect();

    while !work_vars.is_empty() || !work_funcs.is_empty() {
        while let Some(v) = work_vars.pop() {
            if let Some(&idx) = const_index.get(&v) {
                if !keep_items[idx] {
                    keep_items[idx] = true;
                    if let parse::TopItem::Stmt(s) = &lib.items[idx] {
                        let mut rv = BTreeSet::new();
                        let mut rf = BTreeSet::new();
                        collect_stmt_refs(s, &mut rv, &mut rf);
                        work_vars.extend(rv);
                        work_funcs.extend(rf);
                    }
                }
            }
        }
        while let Some(fn_name) = work_funcs.pop() {
            if let Some(&idx) = func_index.get(&fn_name) {
                if !keep_items[idx] {
                    keep_items[idx] = true;
                    if let parse::TopItem::Func(f) = &lib.items[idx] {
                        let mut rv = BTreeSet::new();
                        let mut rf = BTreeSet::new();
                        for s in &f.body {
                            collect_stmt_refs(s, &mut rv, &mut rf);
                        }
                        work_vars.extend(rv);
                        work_funcs.extend(rf);
                    }
                }
            }
        }
    }

    let items: Vec<parse::TopItem> = lib
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| keep_items[i].then(|| item.clone()))
        .collect();
    Some(parse::Program {
        imports: Vec::new(),
        items,
    })
}
