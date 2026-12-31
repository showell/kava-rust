use kava_lower::OverflowCheck;
use kava_vocab::{BinOp, IntegerType, Relation, ScalarType, Trap};

use crate::leb::{i64_const, local_get, local_set, VAL_I64, VOID};
use crate::routines::emit_trap_call;

pub(crate) fn compare_opcode(rel: Relation, ty: ScalarType) -> u8 {
    match ty {
        ScalarType::F64 => match rel {
            Relation::Equal => 0x61,
            Relation::NotEqual => 0x62,
            Relation::Less => 0x63,
            Relation::Greater => 0x64,
            Relation::LessEqual => 0x65,
            Relation::GreaterEqual => 0x66,
        },
        ScalarType::Int(it) => match (rel, it.is_signed()) {
            (Relation::Equal, _) => 0x51,
            (Relation::NotEqual, _) => 0x52,
            (Relation::Less, true) => 0x53,
            (Relation::Less, false) => 0x54,
            (Relation::Greater, true) => 0x55,
            (Relation::Greater, false) => 0x56,
            (Relation::LessEqual, true) => 0x57,
            (Relation::LessEqual, false) => 0x58,
            (Relation::GreaterEqual, true) => 0x59,
            (Relation::GreaterEqual, false) => 0x5a,
        },
    }
}

fn emit_bounds_check_narrow(code: &mut Vec<u8>, ty: IntegerType, dst: u32) {
    match ty {
        IntegerType::U8 | IntegerType::U32 => {
            local_get(code, dst);
            i64_const(
                code,
                i64::try_from(ty.max_unsigned()).expect("narrow max fits i64"),
            );
            code.push(0x56); // i64.gt_u
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::Overflow(ty));
            code.push(0x0b);
        }
        IntegerType::I32 => {
            local_get(code, dst);
            i64_const(code, ty.min_bits() as i64);
            code.push(0x53); // i64.lt_s
            local_get(code, dst);
            i64_const(code, ty.max_unsigned() as i64);
            code.push(0x55); // i64.gt_s
            code.push(0x72); // i32.or
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::Overflow(ty));
            code.push(0x0b);
        }
        IntegerType::U64 | IntegerType::I64 => {}
    }
}

#[derive(Copy, Clone)]
pub(crate) struct BinaryOp {
    pub(crate) op: BinOp,
    pub(crate) ty: IntegerType,
    pub(crate) overflow: OverflowCheck,
}

pub(crate) fn emit_binary(code: &mut Vec<u8>, bin: BinaryOp, dst: u32, li: u32, ri: u32) {
    let BinaryOp { op, ty, overflow } = bin;
    let fast_opcode = match (overflow, op) {
        (OverflowCheck::Proven, BinOp::Add) => Some(0x7c), // i64.add
        (OverflowCheck::Proven, BinOp::Sub) => Some(0x7d), // i64.sub
        (OverflowCheck::Proven, BinOp::Mul) => Some(0x7e), // i64.mul
        (OverflowCheck::NonNegDiv, BinOp::Div) => Some(0x80), // i64.div_u (proven lhs >= 0, rhs > 0)
        (OverflowCheck::NonNegDiv, BinOp::Rem) => Some(0x82), // i64.rem_u (proven lhs >= 0, rhs > 0)
        (OverflowCheck::Checked | OverflowCheck::Proven | OverflowCheck::NonNegDiv, _) => None,
    };
    if let Some(opcode) = fast_opcode {
        local_get(code, li);
        local_get(code, ri);
        code.push(opcode);
        local_set(code, dst);
        return;
    }

    match (op, ty.is_signed()) {
        (BinOp::Add, true) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7c);
            local_set(code, dst);
            if ty == IntegerType::I64 {
                local_get(code, li);
                local_get(code, dst);
                code.push(0x85);
                local_get(code, ri);
                local_get(code, dst);
                code.push(0x85);
                code.push(0x83);
                i64_const(code, 0);
                code.push(0x53);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
            } else {
                emit_bounds_check_narrow(code, ty, dst);
            }
        }
        (BinOp::Sub, true) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7d);
            local_set(code, dst);
            if ty == IntegerType::I64 {
                local_get(code, li);
                local_get(code, ri);
                code.push(0x85);
                local_get(code, li);
                local_get(code, dst);
                code.push(0x85);
                code.push(0x83);
                i64_const(code, 0);
                code.push(0x53);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
            } else {
                emit_bounds_check_narrow(code, ty, dst);
            }
        }
        (BinOp::Mul, true) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7e);
            local_set(code, dst);
            if ty == IntegerType::I64 {
                local_get(code, ri);
                i64_const(code, 0);
                code.push(0x52);
                code.push(0x04);
                code.push(VOID);
                local_get(code, li);
                i64_const(code, i64::MIN);
                code.push(0x51);
                local_get(code, ri);
                i64_const(code, -1);
                code.push(0x51);
                code.push(0x71);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
                local_get(code, dst);
                local_get(code, ri);
                code.push(0x7f);
                local_get(code, li);
                code.push(0x52);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
                code.push(0x0b);
            } else {
                emit_bounds_check_narrow(code, ty, dst);
            }
        }
        (BinOp::Add, false) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7c);
            local_set(code, dst);
            if ty == IntegerType::U64 {
                local_get(code, dst);
                local_get(code, li);
                code.push(0x54);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
            } else {
                emit_bounds_check_narrow(code, ty, dst);
            }
        }
        (BinOp::Sub, false) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x54);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::Overflow(ty));
            code.push(0x0b);
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7d);
            local_set(code, dst);
        }
        (BinOp::Mul, false) => {
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7e);
            local_set(code, dst);
            if ty == IntegerType::U64 {
                local_get(code, ri);
                i64_const(code, 0);
                code.push(0x52);
                code.push(0x04);
                code.push(VOID);
                local_get(code, dst);
                local_get(code, ri);
                code.push(0x80);
                local_get(code, li);
                code.push(0x52);
                code.push(0x04);
                code.push(VOID);
                emit_trap_call(code, Trap::Overflow(ty));
                code.push(0x0b);
                code.push(0x0b);
            } else {
                emit_bounds_check_narrow(code, ty, dst);
            }
        }
        (BinOp::Div, true) => {
            let min_v = ty.min_bits() as i64;
            local_get(code, ri);
            i64_const(code, 0);
            code.push(0x51);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::DivisionByZero);
            code.push(0x0b);
            local_get(code, li);
            i64_const(code, min_v);
            code.push(0x51);
            local_get(code, ri);
            i64_const(code, -1);
            code.push(0x51);
            code.push(0x71);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::Overflow(ty));
            code.push(0x0b);
            local_get(code, li);
            local_get(code, ri);
            code.push(0x7f);
            local_set(code, dst);
        }
        (BinOp::Div, false) => {
            local_get(code, ri);
            i64_const(code, 0);
            code.push(0x51);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::DivisionByZero);
            code.push(0x0b);
            local_get(code, li);
            local_get(code, ri);
            code.push(0x80);
            local_set(code, dst);
        }
        (BinOp::Rem, true) => {
            local_get(code, ri);
            i64_const(code, 0);
            code.push(0x51);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::DivisionByZero);
            code.push(0x0b);
            local_get(code, ri);
            i64_const(code, -1);
            code.push(0x51);
            code.push(0x04);
            code.push(VAL_I64);
            i64_const(code, 0);
            code.push(0x05);
            local_get(code, li);
            local_get(code, ri);
            code.push(0x81);
            code.push(0x0b);
            local_set(code, dst);
        }
        (BinOp::Rem, false) => {
            local_get(code, ri);
            i64_const(code, 0);
            code.push(0x51);
            code.push(0x04);
            code.push(VOID);
            emit_trap_call(code, Trap::DivisionByZero);
            code.push(0x0b);
            local_get(code, li);
            local_get(code, ri);
            code.push(0x82);
            local_set(code, dst);
        }
    }
}
