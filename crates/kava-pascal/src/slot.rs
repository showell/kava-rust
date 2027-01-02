use std::fmt::Write as _;

use kava_lower::{FuncId, LowerArg, SlotArrayGlobalId, SlotArrayLayout, SlotArrayRef, SlotRef, ValueId};
use kava_vocab::{Id, PrimaryMap, Trap};

use crate::{bits, func_name, temp_name, trap_args};

pub(crate) fn slot_arr_and_off(slot: SlotRef, off: u32) -> (String, String) {
    match slot {
        SlotRef::Global(sg) => (format!("sg{}", sg.index()), format!("{off}")),
        SlotRef::Local(sl) => (format!("sl{}", sl.index()), format!("{off}")),
        SlotRef::Param(sp) => {
            let name = format!("sp{}", sp.index());
            let off_expr = if off == 0 {
                format!("{name}_off")
            } else {
                format!("{name}_off + {off}")
            };
            (name, off_expr)
        }
        SlotRef::Ret => {
            let off_expr = if off == 0 {
                "sret_off".to_owned()
            } else {
                format!("sret_off + {off}")
            };
            ("sret".to_owned(), off_expr)
        }
    }
}

pub(crate) fn slot_array_ref(r: SlotArrayRef) -> String {
    match r {
        SlotArrayRef::Global(id) => bits(id.index() as u64),
        SlotArrayRef::Param(id) => format!("sa{}", id.index()),
    }
}

pub(crate) fn emit_slot_array_table_setup(
    out: &mut String,
    layouts: &PrimaryMap<SlotArrayGlobalId, SlotArrayLayout>,
) {
    if layouts.is_empty() {
        return;
    }
    writeln!(out, "  Size_slot_array_table({});", layouts.len()).expect("write");
    for (id, &layout) in layouts.iter() {
        writeln!(
            out,
            "  Init_slot_array({}, {}, {});",
            id.index(),
            layout.elem_words,
            layout.elem_byte_size
        )
        .expect("write");
    }
}

pub(crate) fn arg_text(arg: &LowerArg) -> String {
    match *arg {
        LowerArg::Scalar(v) | LowerArg::ArrayHandle(v) | LowerArg::SlotArrayHandle(v) => {
            temp_name(v)
        }
        LowerArg::Slot { slot, offset } => {
            let (arr, off) = slot_arr_and_off(slot, offset);
            format!("{arr}, {off}")
        }
    }
}

pub(crate) enum SlotStmt<'a> {
    Copy {
        dst: SlotRef,
        dst_off: u32,
        src: SlotRef,
        src_off: u32,
        len: u32,
    },
    SetWord {
        dst: SlotRef,
        offset: u32,
        value: ValueId,
    },
    Zero {
        dst: SlotRef,
        offset: u32,
        len: u32,
    },
    InitArray {
        id: SlotArrayGlobalId,
        layout: SlotArrayLayout,
    },
    ArrayGet {
        array: SlotArrayRef,
        index: ValueId,
        src_off: u32,
        dst: SlotRef,
        dst_off: u32,
        len: u32,
    },
    ArraySet {
        array: SlotArrayRef,
        index: ValueId,
        src: SlotRef,
        src_off: u32,
    },
    ArrayPush {
        array: SlotArrayRef,
        src: SlotRef,
        src_off: u32,
    },
    ArrayPop {
        array: SlotArrayRef,
    },
    ArrayClear {
        array: SlotArrayRef,
    },
    CallSlot {
        func: FuncId,
        args: &'a [LowerArg],
        ret_dst: SlotRef,
        ret_dst_off: u32,
    },
}

pub(crate) fn emit_slot_stmt(out: &mut String, indent: &str, stmt: SlotStmt<'_>) {
    match stmt {
        SlotStmt::Copy {
            dst,
            dst_off,
            src,
            src_off,
            len,
        } => {
            let (da, doff) = slot_arr_and_off(dst, dst_off);
            let (sa, soff) = slot_arr_and_off(src, src_off);
            writeln!(out, "{indent}Slot_copy({da}, {doff}, {sa}, {soff}, {len});").expect("write");
        }
        SlotStmt::SetWord { dst, offset, value } => {
            let (da, doff) = slot_arr_and_off(dst, offset);
            writeln!(out, "{indent}{da}[{doff}] := {};", temp_name(value)).expect("write");
        }
        SlotStmt::Zero { dst, offset, len } => {
            let (da, doff) = slot_arr_and_off(dst, offset);
            writeln!(out, "{indent}Slot_zero({da}, {doff}, {len});").expect("write");
        }
        SlotStmt::InitArray { id, layout } => {
            writeln!(
                out,
                "{indent}Init_slot_array({}, {}, {});",
                id.index(),
                layout.elem_words,
                layout.elem_byte_size
            )
            .expect("write");
        }
        SlotStmt::ArrayGet {
            array,
            index,
            src_off,
            dst,
            dst_off,
            len,
        } => {
            let (da, doff) = slot_arr_and_off(dst, dst_off);
            writeln!(
                out,
                "{indent}Slot_array_get({}, {}, {src_off}, {da}, {doff}, {len}, {});",
                slot_array_ref(array),
                temp_name(index),
                trap_args(Trap::IndexOutOfBounds)
            )
            .expect("write");
        }
        SlotStmt::ArraySet {
            array,
            index,
            src,
            src_off,
        } => {
            let (sa, soff) = slot_arr_and_off(src, src_off);
            writeln!(
                out,
                "{indent}Slot_array_set({}, {}, {sa}, {soff}, {});",
                slot_array_ref(array),
                temp_name(index),
                trap_args(Trap::IndexOutOfBounds)
            )
            .expect("write");
        }
        SlotStmt::ArrayPush {
            array,
            src,
            src_off,
        } => {
            let (sa, soff) = slot_arr_and_off(src, src_off);
            writeln!(
                out,
                "{indent}Slot_array_push({}, {sa}, {soff}, {});",
                slot_array_ref(array),
                trap_args(Trap::OutOfMemory)
            )
            .expect("write");
        }
        SlotStmt::ArrayPop { array } => {
            writeln!(
                out,
                "{indent}Slot_array_pop({}, {});",
                slot_array_ref(array),
                trap_args(Trap::IndexOutOfBounds)
            )
            .expect("write");
        }
        SlotStmt::ArrayClear { array } => {
            writeln!(out, "{indent}Slot_array_clear({});", slot_array_ref(array)).expect("write");
        }
        SlotStmt::CallSlot {
            func,
            args,
            ret_dst,
            ret_dst_off,
        } => {
            let mut rendered: Vec<String> = args.iter().map(arg_text).collect();
            let (ra, roff) = slot_arr_and_off(ret_dst, ret_dst_off);
            rendered.push(ra);
            rendered.push(roff);
            writeln!(
                out,
                "{indent}{}({});",
                func_name(func.index()),
                rendered.join(", ")
            )
            .expect("write");
        }
    }
}
