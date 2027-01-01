use std::collections::BTreeSet;

use kava_lex::Position;
use kava_vocab::PrimaryMap;

use crate::ir::{ArgExpr, ArrayExpr, BoolExpr, FuncDef, FuncId, ScalarExpr, Stmt};
use crate::refusal::Refusal;

fn collect_array_expr_callees(expr: &ArrayExpr, out: &mut BTreeSet<FuncId>) {
    match expr {
        ArrayExpr::Ref(_) => {}
        ArrayExpr::If {
            cond,
            then_arr,
            else_arr,
        } => {
            collect_bool_callees(cond, out);
            collect_array_expr_callees(then_arr, out);
            collect_array_expr_callees(else_arr, out);
        }
    }
}

fn collect_arg_callees(arg: &ArgExpr, out: &mut BTreeSet<FuncId>) {
    match arg {
        ArgExpr::Scalar(e) => collect_scalar_callees(e, out),
        ArgExpr::Array(a) => collect_array_expr_callees(a, out),
    }
}

fn collect_bool_callees(cond: &BoolExpr, out: &mut BTreeSet<FuncId>) {
    match cond {
        BoolExpr::Compare { left, right, .. } => {
            collect_scalar_callees(left, out);
            collect_scalar_callees(right, out);
        }
        BoolExpr::Not(inner) => collect_bool_callees(inner, out),
        BoolExpr::And(l, r) | BoolExpr::Or(l, r) => {
            collect_bool_callees(l, out);
            collect_bool_callees(r, out);
        }
    }
}

fn collect_scalar_callees(expr: &ScalarExpr, out: &mut BTreeSet<FuncId>) {
    match expr {
        ScalarExpr::Literal { .. }
        | ScalarExpr::StringLiteral(_)
        | ScalarExpr::Var { .. }
        | ScalarExpr::MatchBind { .. }
        | ScalarExpr::ArrayLen { .. } => {}
        ScalarExpr::EnumVariant { payload, .. } => {
            for e in payload {
                collect_scalar_callees(e, out);
            }
        }
        ScalarExpr::Binary { left, right, .. }
        | ScalarExpr::F64Binary { left, right, .. }
        | ScalarExpr::StringConcat { left, right }
        | ScalarExpr::AffineBinary { left, right, .. }
        | ScalarExpr::AffineDot { left, right }
        | ScalarExpr::AffineCross { left, right, .. } => {
            collect_scalar_callees(left, out);
            collect_scalar_callees(right, out);
        }
        ScalarExpr::AffineScale { vec, scalar, .. } => {
            collect_scalar_callees(vec, out);
            collect_scalar_callees(scalar, out);
        }
        ScalarExpr::F64Negate(e)
        | ScalarExpr::Sqrt(e)
        | ScalarExpr::ToF64 { value: e, .. }
        | ScalarExpr::RoundToI64 { value: e, .. }
        | ScalarExpr::RoundToU8 { value: e }
        | ScalarExpr::Widen { value: e, .. }
        | ScalarExpr::ArrayGet { index: e, .. }
        | ScalarExpr::StringLen(e)
        | ScalarExpr::ToString { value: e, .. }
        | ScalarExpr::FieldGet { base: e, .. }
        | ScalarExpr::AffineNegate { inner: e, .. }
        | ScalarExpr::AffineNorm { inner: e } => collect_scalar_callees(e, out),
        ScalarExpr::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            collect_bool_callees(cond, out);
            collect_scalar_callees(then_expr, out);
            collect_scalar_callees(else_expr, out);
        }
        ScalarExpr::Call { func, args, .. } => {
            out.insert(*func);
            for a in args {
                collect_arg_callees(a, out);
            }
        }
        ScalarExpr::RecordLit { fields, .. } => {
            for (_, e) in fields {
                collect_scalar_callees(e, out);
            }
        }
        ScalarExpr::RecordUpdate { base, updates, .. } => {
            collect_scalar_callees(base, out);
            for (_, e) in updates {
                collect_scalar_callees(e, out);
            }
        }
        ScalarExpr::Match {
            scrutinee, arms, ..
        } => {
            collect_scalar_callees(scrutinee, out);
            for a in arms {
                collect_scalar_callees(&a.value, out);
            }
        }
    }
}

fn collect_stmt_callees(stmts: &[Stmt], out: &mut BTreeSet<FuncId>) {
    for stmt in stmts {
        match stmt {
            Stmt::Bind(_, e)
            | Stmt::Assign(_, e)
            | Stmt::ArrayPush { value: e, .. }
            | Stmt::Print { value: e, .. }
            | Stmt::Background { color: e }
            | Stmt::Fill { color: e }
            | Stmt::Frame { ms: e }
            | Stmt::WriteBin { value: e, .. } => collect_scalar_callees(e, out),
            Stmt::InitArray { elements, .. } => {
                for e in elements {
                    collect_scalar_callees(e, out);
                }
            }
            Stmt::ArraySet { index, value, .. } => {
                collect_scalar_callees(index, out);
                collect_scalar_callees(value, out);
            }
            Stmt::ArrayPop { .. }
            | Stmt::ArrayClear { .. }
            | Stmt::Break
            | Stmt::Continue
            | Stmt::Polygon { .. }
            | Stmt::WriteFlush => {}
            Stmt::While { cond, body } => {
                collect_bool_callees(cond, out);
                collect_stmt_callees(body, out);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                collect_scalar_callees(lo, out);
                collect_scalar_callees(hi, out);
                collect_stmt_callees(body, out);
            }
            Stmt::If {
                cond,
                then_body,
                else_body,
            } => {
                collect_bool_callees(cond, out);
                collect_stmt_callees(then_body, out);
                collect_stmt_callees(else_body, out);
            }
            Stmt::Match {
                scrutinee, arms, ..
            } => {
                collect_scalar_callees(scrutinee, out);
                for a in arms {
                    collect_stmt_callees(&a.body, out);
                }
            }
            Stmt::Expect { left, right, .. } => {
                collect_scalar_callees(left, out);
                collect_scalar_callees(right, out);
            }
            Stmt::Ensure { cond, msg, .. } => {
                collect_bool_callees(cond, out);
                collect_scalar_callees(msg, out);
            }
            Stmt::Fail { msg, .. } => collect_scalar_callees(msg, out),
            Stmt::Return(expr) => {
                if let Some(e) = expr {
                    collect_scalar_callees(e, out);
                }
            }
            Stmt::CallVoid { func, args } => {
                out.insert(*func);
                for a in args {
                    collect_arg_callees(a, out);
                }
            }
            Stmt::Line { x1, y1, x2, y2 } => {
                collect_scalar_callees(x1, out);
                collect_scalar_callees(y1, out);
                collect_scalar_callees(x2, out);
                collect_scalar_callees(y2, out);
            }
            Stmt::Stroke { color, width } => {
                collect_scalar_callees(color, out);
                collect_scalar_callees(width, out);
            }
            Stmt::Circle { cx, cy, r } => {
                collect_scalar_callees(cx, out);
                collect_scalar_callees(cy, out);
                collect_scalar_callees(r, out);
            }
        }
    }
}

pub(crate) fn check_local_array_cycles(
    checked_funcs: &PrimaryMap<FuncId, Option<FuncDef>>,
    local_array_sites: &PrimaryMap<FuncId, Option<(String, Option<String>, Position)>>,
) -> Result<(), Refusal> {
    let mut edges: PrimaryMap<FuncId, BTreeSet<FuncId>> = PrimaryMap::new();
    for (_, slot) in checked_funcs.iter() {
        let mut callees = BTreeSet::new();
        if let Some(def) = slot {
            collect_stmt_callees(&def.body, &mut callees);
        }
        edges.push(callees);
    }
    for (id, site) in local_array_sites.iter() {
        let Some((name, module, at)) = site else {
            continue;
        };
        let mut visited = BTreeSet::new();
        let mut stack: Vec<FuncId> = edges.get(id).iter().copied().collect();
        while let Some(cur) = stack.pop() {
            if cur == id {
                let err = Refusal::LocalArrayInRecursiveFunc {
                    name: name.clone(),
                    at: *at,
                };
                return Err(match module {
                    Some(m) => Refusal::in_module(m, err.text()),
                    None => err,
                });
            }
            if visited.insert(cur) {
                for &next in edges.get(cur) {
                    stack.push(next);
                }
            }
        }
    }
    Ok(())
}
