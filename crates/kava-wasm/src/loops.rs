use std::collections::BTreeMap;

use kava_lower::{visit_stmts, ArrayRef, Cond, LoopGuard, Stmt};

use crate::leb::{i32_const, leb_u32, local_set, VOID};
use crate::op::{emit_array_len_i32, emit_cond, push_header_addr};
use crate::routines::i32_load;
use crate::stmt::{emit_stmts_with, EmitCtx};

fn collect_hoist_needs(stmts: &[Stmt], out: &mut BTreeMap<ArrayRef, bool>) {
    visit_stmts(stmts, &mut |stmt| {
        if let Stmt::While { facts, .. } = stmt {
            for u in &facts.stable_arrays {
                let entry = out.entry(u.array).or_insert(false);
                *entry = *entry || u.needs_len;
            }
        }
    });
}

pub(crate) fn alloc_hoist_slots(
    stmts: &[Stmt],
    first_i32_local: u32,
) -> (BTreeMap<ArrayRef, (u32, Option<u32>)>, u32) {
    let mut needs = BTreeMap::new();
    collect_hoist_needs(stmts, &mut needs);
    let mut next = first_i32_local;
    let mut slots = BTreeMap::new();
    for (arr, needs_len) in needs {
        let ptr_loc = next;
        next += 1;
        let len_loc = if needs_len {
            let l = next;
            next += 1;
            Some(l)
        } else {
            None
        };
        slots.insert(arr, (ptr_loc, len_loc));
    }
    (slots, next - first_i32_local)
}

#[derive(Copy, Clone)]
pub(crate) struct LoopScope<'a> {
    pub(crate) guard: Option<&'a LoopGuard>,
    pub(crate) allow_versioning: bool,
    /// `(break_depth, continue_depth)` relative to the current Wasm structured
    /// control-flow nesting inside the innermost `Stmt::While` body.
    pub(crate) loop_depth: Option<(u32, u32)>,
}

impl LoopScope<'_> {
    pub(crate) fn enter_block(self) -> Self {
        Self {
            loop_depth: self.loop_depth.map(|(b, c)| (b + 1, c + 1)),
            ..self
        }
    }
}

pub(crate) struct WhileParts<'a> {
    pub(crate) cond_stmts: &'a [Stmt],
    pub(crate) cond: &'a Cond,
    pub(crate) body: &'a [Stmt],
    pub(crate) facts: &'a kava_lower::LoopFacts,
}

fn emit_while_loop(
    code: &mut Vec<u8>,
    parts: WhileParts<'_>,
    scope: LoopScope<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    let WhileParts {
        cond_stmts,
        cond,
        body,
        facts,
    } = parts;
    let guard = scope.guard;
    let allow_versioning = scope.allow_versioning;
    let mut saved: Vec<(ArrayRef, Option<(u32, Option<u32>)>)> = Vec::new();
    for u in &facts.stable_arrays {
        let guarded = guard.is_some_and(|g| g.elides_len_hoist(u.array));
        let needs_len = u.needs_len && !guarded;
        let prev = ctx.active_hoists.get(&u.array).copied();
        let already_ok = matches!(prev, Some((_, len)) if !needs_len || len.is_some());
        if already_ok {
            continue;
        }
        let (ptr_loc, len_loc) = ctx.hoist_slots[&u.array];
        if prev.is_none() {
            push_header_addr(code, u.array, ctx);
            i32_load(code, 0);
            local_set(code, ptr_loc);
        }
        debug_assert!(!needs_len || len_loc.is_some(), "allocated len local");
        let loaded_len = if let (true, Some(l)) = (needs_len, len_loc) {
            push_header_addr(code, u.array, ctx);
            i32_load(code, 4);
            local_set(code, l);
            Some(l)
        } else {
            prev.and_then(|(_, l)| l)
        };
        saved.push((u.array, prev));
        ctx.active_hoists.insert(u.array, (ptr_loc, loaded_len));
    }

    code.push(0x02);
    code.push(VOID);
    code.push(0x03);
    code.push(VOID);
    let cond_guard = match guard {
        Some(LoopGuard::ArrayLen(_)) => None,
        other => other,
    };
    emit_stmts_with(
        code,
        cond_stmts,
        LoopScope {
            guard: cond_guard,
            allow_versioning,
            loop_depth: None,
        },
        ctx,
    );
    emit_cond(code, cond, ctx);
    code.push(0x45);
    code.push(0x0d);
    leb_u32(code, 1);
    emit_stmts_with(
        code,
        body,
        LoopScope {
            guard,
            allow_versioning,
            loop_depth: Some((1, 0)),
        },
        ctx,
    );
    code.push(0x0c);
    leb_u32(code, 0);
    code.push(0x0b);
    code.push(0x0b);

    for (arr, prev) in saved.into_iter().rev() {
        match prev {
            Some(p) => {
                ctx.active_hoists.insert(arr, p);
            }
            None => {
                ctx.active_hoists.remove(&arr);
            }
        }
    }
}

pub(crate) fn emit_while_stmt(
    code: &mut Vec<u8>,
    parts: WhileParts<'_>,
    scope: LoopScope<'_>,
    ctx: &mut EmitCtx<'_>,
) {
    if scope.allow_versioning {
        if let Some(loop_guard) = &parts.facts.guard {
            match loop_guard {
                LoopGuard::ArrayLen(bg) => {
                    for (idx, &other) in bg.guarded_arrays.iter().enumerate() {
                        emit_array_len_i32(code, other, ctx);
                        emit_array_len_i32(code, bg.limit, ctx);
                        code.push(0x4f); // i32.ge_u
                        if idx > 0 {
                            code.push(0x71); // i32.and
                        }
                    }
                }
                LoopGuard::ConstLens(cgs) => {
                    for (idx, cg) in cgs.iter().enumerate() {
                        if let Ok(min_u32) = u32::try_from(cg.min_len) {
                            emit_array_len_i32(code, cg.array, ctx);
                            i32_const(code, min_u32);
                            code.push(0x4f); // i32.ge_u
                        } else {
                            i32_const(code, 0);
                        }
                        if idx > 0 {
                            code.push(0x71); // i32.and
                        }
                    }
                }
            }
            code.push(0x04);
            code.push(VOID);
            emit_while_loop(
                code,
                WhileParts {
                    cond_stmts: parts.cond_stmts,
                    cond: parts.cond,
                    body: parts.body,
                    facts: parts.facts,
                },
                LoopScope {
                    guard: Some(loop_guard),
                    allow_versioning: false,
                    loop_depth: None,
                },
                ctx,
            );
            code.push(0x05);
            emit_while_loop(
                code,
                parts,
                LoopScope {
                    guard: scope.guard,
                    allow_versioning: false,
                    loop_depth: None,
                },
                ctx,
            );
            code.push(0x0b);
            return;
        }
    }
    emit_while_loop(code, parts, scope, ctx);
}
