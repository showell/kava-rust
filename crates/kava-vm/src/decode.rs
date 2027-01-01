use std::collections::BTreeSet;

use kava_lower::{
    ArrayGlobalId, ArrayParamId, ArrayRef, Cond, FuncId, LocalId, LowerArg, LowerFunc,
    LowerProgram, Op, ParamSlot, Stmt, ToStringFmt, ValueFmt, ValueId, Var,
};
use kava_vocab::{
    BinOp, F64Op, FailKind, Id, IntegerType, Relation, Rounding, ScalarType, MAX_STMT_NESTING,
};

use crate::codec::{
    DecodeError, MAGIC, TAG_ARG_ARRAY, TAG_ARG_INT, TAG_ARR_GLOBAL, TAG_ARR_PARAM,
    TAG_COND_COMPARE, TAG_COND_STRING_EQ, TAG_FMT_ENUM, TAG_FMT_SCALAR, TAG_FMT_STRING,
    TAG_OP_ARRAY_GET, TAG_OP_ARRAY_HANDLE, TAG_OP_ARRAY_LEN, TAG_OP_BINARY, TAG_OP_CALL,
    TAG_OP_CONST, TAG_OP_CONST_STRING, TAG_OP_F64_BINARY, TAG_OP_F64_NEGATE, TAG_OP_LOAD_VAR,
    TAG_OP_ROUND_TO_I64, TAG_OP_ROUND_TO_U8, TAG_OP_SQRT, TAG_OP_STRING_CONCAT, TAG_OP_STRING_LEN,
    TAG_OP_TO_F64, TAG_OP_TO_STRING, TAG_STMT_ARRAY_CLEAR, TAG_STMT_ARRAY_POP, TAG_STMT_ARRAY_PUSH,
    TAG_STMT_ARRAY_SET, TAG_STMT_BACKGROUND, TAG_STMT_BREAK, TAG_STMT_CALL_MULTI,
    TAG_STMT_CALL_VOID, TAG_STMT_CIRCLE, TAG_STMT_CONTINUE, TAG_STMT_DEF, TAG_STMT_EXPECT,
    TAG_STMT_FAIL, TAG_STMT_FILL, TAG_STMT_FRAME, TAG_STMT_IF_ELSE, TAG_STMT_IF_STMT,
    TAG_STMT_INIT_ARRAY, TAG_STMT_LINE, TAG_STMT_POLYGON, TAG_STMT_PRINT, TAG_STMT_RETURN,
    TAG_STMT_STORE_VAR, TAG_STMT_STROKE, TAG_STMT_WHILE, TAG_STMT_WRITE_BIN, TAG_STMT_WRITE_FLUSH,
    TAG_VAR_GLOBAL, TAG_VAR_LOCAL, VERSION,
};
use crate::validate::validate_program;

#[derive(Copy, Clone)]
struct Counts {
    enums: usize,
    strings: usize,
    globals: usize,
    arrays: usize,
    funcs: usize,
    locals: usize,
    array_params: usize,
    values: usize,
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, DecodeError> {
        let b = *self.bytes.get(self.pos).ok_or(DecodeError { at_byte: self.pos })?;
        self.pos += 1;
        Ok(b)
    }

    fn slice(&mut self, len: usize) -> Result<&'a [u8], DecodeError> {
        let end = self.pos.checked_add(len).ok_or(DecodeError { at_byte: self.pos })?;
        let out = self.bytes.get(self.pos..end).ok_or(DecodeError { at_byte: self.pos })?;
        self.pos = end;
        Ok(out)
    }

    fn read_value_fmt(&mut self, enum_count: usize) -> Result<ValueFmt, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            TAG_FMT_SCALAR => Ok(ValueFmt::Scalar(self.read_tag(ScalarType::from_tag)?)),
            TAG_FMT_ENUM => {
                let idx = self.read_index(enum_count)?;
                Ok(ValueFmt::Enum(u32::try_from(idx).expect("enum idx fits u32")))
            }
            TAG_FMT_STRING => Ok(ValueFmt::String),
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_bool(&mut self) -> Result<bool, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_tag<T>(&mut self, from_tag: fn(u8) -> Option<T>) -> Result<T, DecodeError> {
        let at = self.pos;
        from_tag(self.byte()?).ok_or(DecodeError { at_byte: at })
    }

    fn read_scalar_types(&mut self, max_slots: usize) -> Result<Vec<ScalarType>, DecodeError> {
        let at = self.pos;
        let count = self.read_count(1)?;
        if count > max_slots {
            return Err(DecodeError { at_byte: at });
        }
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            out.push(self.read_tag(ScalarType::from_tag)?);
        }
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(4).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 4] = slice.try_into().expect("4 bytes");
        self.pos = end;
        Ok(u32::from_le_bytes(arr))
    }

    fn u64(&mut self) -> Result<u64, DecodeError> {
        let start = self.pos;
        let end = start.checked_add(8).ok_or(DecodeError { at_byte: start })?;
        let slice = self.bytes.get(start..end).ok_or(DecodeError { at_byte: start })?;
        let arr: [u8; 8] = slice.try_into().expect("8 bytes");
        self.pos = end;
        Ok(u64::from_le_bytes(arr))
    }

    fn read_index(&mut self, limit: usize) -> Result<usize, DecodeError> {
        let at = self.pos;
        let idx = self.u32()? as usize;
        if idx >= limit {
            return Err(DecodeError { at_byte: at });
        }
        Ok(idx)
    }

    fn read_val(&mut self, c: Counts) -> Result<ValueId, DecodeError> {
        Ok(ValueId::from_index(self.read_index(c.values)?))
    }

    fn read_var(&mut self, c: Counts) -> Result<Var, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_VAR_GLOBAL => Ok(Var::Global(kava_lower::GlobalId::from_index(
                self.read_index(c.globals)?,
            ))),
            TAG_VAR_LOCAL => Ok(Var::Local(LocalId::from_index(self.read_index(c.locals)?))),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_array_ref(&mut self, c: Counts) -> Result<ArrayRef, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_ARR_GLOBAL => Ok(ArrayRef::Global(ArrayGlobalId::from_index(
                self.read_index(c.arrays)?,
            ))),
            TAG_ARR_PARAM => Ok(ArrayRef::Param(ArrayParamId::from_index(
                self.read_index(c.array_params)?,
            ))),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_count(&mut self, min_elem_bytes: usize) -> Result<usize, DecodeError> {
        let at = self.pos;
        let n = self.u32()? as usize;
        let rem = self.bytes.len().saturating_sub(self.pos);
        if n > rem / min_elem_bytes {
            return Err(DecodeError { at_byte: at });
        }
        Ok(n)
    }

    fn read_args(&mut self, c: Counts) -> Result<Vec<LowerArg>, DecodeError> {
        let argc = self.read_count(5)?;
        let mut args = Vec::with_capacity(argc);
        for _ in 0..argc {
            let tag_at = self.pos;
            match self.byte()? {
                TAG_ARG_INT => args.push(LowerArg::Scalar(self.read_val(c)?)),
                TAG_ARG_ARRAY => args.push(LowerArg::ArrayHandle(self.read_val(c)?)),
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        Ok(args)
    }

    fn read_cond(&mut self, c: Counts) -> Result<Cond, DecodeError> {
        let at = self.pos;
        match self.byte()? {
            TAG_COND_COMPARE => {
                let rel = self.read_tag(Relation::from_tag)?;
                let ty = self.read_tag(ScalarType::from_tag)?;
                let left = self.read_val(c)?;
                let right = self.read_val(c)?;
                Ok(Cond::Compare {
                    rel,
                    ty,
                    left,
                    right,
                })
            }
            TAG_COND_STRING_EQ => {
                let equal = self.read_bool()?;
                let left = self.read_val(c)?;
                let right = self.read_val(c)?;
                Ok(Cond::StringEq { equal, left, right })
            }
            _ => Err(DecodeError { at_byte: at }),
        }
    }

    fn read_op(&mut self, c: Counts) -> Result<Op, DecodeError> {
        let tag_at = self.pos;
        match self.byte()? {
            TAG_OP_CONST => Ok(Op::ConstBits(self.u64()?)),
            TAG_OP_CONST_STRING => {
                let idx = self.read_index(c.strings)?;
                Ok(Op::ConstString(u32::try_from(idx).expect("string idx fits u32")))
            }
            TAG_OP_STRING_CONCAT => Ok(Op::StringConcat {
                left: self.read_val(c)?,
                right: self.read_val(c)?,
            }),
            TAG_OP_STRING_LEN => Ok(Op::StringLen(self.read_val(c)?)),
            TAG_OP_TO_STRING => {
                let fmt_at = self.pos;
                let fmt = match self.read_value_fmt(c.enums)? {
                    ValueFmt::Scalar(ty) => ToStringFmt::Scalar(ty),
                    ValueFmt::Enum(idx) => ToStringFmt::Enum(idx),
                    ValueFmt::String => return Err(DecodeError { at_byte: fmt_at }),
                };
                Ok(Op::ToString {
                    fmt,
                    value: self.read_val(c)?,
                })
            }
            TAG_OP_LOAD_VAR => Ok(Op::LoadVar(self.read_var(c)?)),
            TAG_OP_BINARY => Ok(Op::Binary {
                op: self.read_tag(BinOp::from_tag)?,
                ty: self.read_tag(IntegerType::from_tag)?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
                overflow: kava_lower::OverflowCheck::Checked,
            }),
            TAG_OP_ARRAY_GET => Ok(Op::ArrayGet {
                elem_ty: self.read_tag(ScalarType::from_tag)?,
                array: self.read_array_ref(c)?,
                index: self.read_val(c)?,
                bounds: kava_lower::BoundsCheck::Checked,
            }),
            TAG_OP_ARRAY_LEN => Ok(Op::ArrayLen(self.read_array_ref(c)?)),
            TAG_OP_ARRAY_HANDLE => Ok(Op::ArrayHandle(self.read_array_ref(c)?)),
            TAG_OP_CALL => Ok(Op::Call {
                func: FuncId::from_index(self.read_index(c.funcs)?),
                args: self.read_args(c)?,
            }),
            TAG_OP_F64_BINARY => Ok(Op::F64Binary {
                op: self.read_tag(F64Op::from_tag)?,
                left: self.read_val(c)?,
                right: self.read_val(c)?,
            }),
            TAG_OP_F64_NEGATE => Ok(Op::F64Negate(self.read_val(c)?)),
            TAG_OP_SQRT => Ok(Op::Sqrt(self.read_val(c)?)),
            TAG_OP_TO_F64 => Ok(Op::ToF64 {
                from: self.read_tag(IntegerType::from_tag)?,
                value: self.read_val(c)?,
            }),
            TAG_OP_ROUND_TO_I64 => Ok(Op::RoundToI64 {
                rounding: self.read_tag(Rounding::from_tag)?,
                value: self.read_val(c)?,
            }),
            TAG_OP_ROUND_TO_U8 => Ok(Op::RoundToU8 {
                value: self.read_val(c)?,
            }),
            _ => Err(DecodeError { at_byte: tag_at }),
        }
    }

    fn read_stmts(&mut self, c: Counts, depth: usize) -> Result<Vec<Stmt>, DecodeError> {
        if depth > MAX_STMT_NESTING {
            return Err(DecodeError { at_byte: self.pos });
        }
        // `Stmt::Break` and `Stmt::Continue` encode as a single tag byte.
        let count = self.read_count(1)?;
        let mut out = Vec::with_capacity(count);
        for _ in 0..count {
            let tag_at = self.pos;
            let stmt = match self.byte()? {
                TAG_STMT_DEF => Stmt::Def(self.read_val(c)?, self.read_op(c)?),
                TAG_STMT_INIT_ARRAY => {
                    let elem_ty = self.read_tag(ScalarType::from_tag)?;
                    let id = ArrayGlobalId::from_index(self.read_index(c.arrays)?);
                    let len = self.read_count(4)?;
                    let mut elements = Vec::with_capacity(len);
                    for _ in 0..len {
                        elements.push(self.read_val(c)?);
                    }
                    Stmt::InitArray {
                        id,
                        elem_ty,
                        elements,
                    }
                }
                TAG_STMT_ARRAY_SET => Stmt::ArraySet {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                    index: self.read_val(c)?,
                    value: self.read_val(c)?,
                    bounds: kava_lower::BoundsCheck::Checked,
                },
                TAG_STMT_ARRAY_PUSH => Stmt::ArrayPush {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                    value: self.read_val(c)?,
                },
                TAG_STMT_ARRAY_POP => Stmt::ArrayPop {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                    bounds: kava_lower::BoundsCheck::Checked,
                },
                TAG_STMT_ARRAY_CLEAR => Stmt::ArrayClear {
                    elem_ty: self.read_tag(ScalarType::from_tag)?,
                    array: self.read_array_ref(c)?,
                },
                TAG_STMT_IF_ELSE => Stmt::IfElse {
                    cond: self.read_cond(c)?,
                    then_stmts: self.read_stmts(c, depth + 1)?,
                    then_result: self.read_val(c)?,
                    else_stmts: self.read_stmts(c, depth + 1)?,
                    else_result: self.read_val(c)?,
                    dst: self.read_val(c)?,
                },
                TAG_STMT_IF_STMT => Stmt::IfStmt {
                    cond: self.read_cond(c)?,
                    then_stmts: self.read_stmts(c, depth + 1)?,
                    else_stmts: self.read_stmts(c, depth + 1)?,
                },
                TAG_STMT_WHILE => Stmt::While {
                    cond_stmts: self.read_stmts(c, depth + 1)?,
                    cond: self.read_cond(c)?,
                    body: self.read_stmts(c, depth + 1)?,
                    facts: kava_lower::LoopFacts::empty(),
                },
                TAG_STMT_EXPECT => Stmt::Expect {
                    rel: self.read_tag(Relation::from_tag)?,
                    fmt: self.read_value_fmt(c.enums)?,
                    line: self.u32()? as usize,
                    column: self.u32()? as usize,
                    left: self.read_val(c)?,
                    right: self.read_val(c)?,
                },
                TAG_STMT_FAIL => Stmt::Fail {
                    kind: self.read_tag(FailKind::from_tag)?,
                    line: self.u32()? as usize,
                    column: self.u32()? as usize,
                    msg: self.read_val(c)?,
                },
                TAG_STMT_STORE_VAR => Stmt::StoreVar(self.read_var(c)?, self.read_val(c)?),
                TAG_STMT_RETURN => {
                    let len = self.read_count(4)?;
                    let mut vals = Vec::with_capacity(len);
                    for _ in 0..len {
                        vals.push(self.read_val(c)?);
                    }
                    Stmt::Return(vals)
                }
                TAG_STMT_BREAK => Stmt::Break,
                TAG_STMT_CONTINUE => Stmt::Continue,
                TAG_STMT_CALL_VOID => Stmt::CallVoid {
                    func: FuncId::from_index(self.read_index(c.funcs)?),
                    args: self.read_args(c)?,
                },
                TAG_STMT_CALL_MULTI => {
                    let len = self.read_count(4)?;
                    let mut dsts = Vec::with_capacity(len);
                    for _ in 0..len {
                        dsts.push(self.read_val(c)?);
                    }
                    Stmt::CallMulti {
                        dsts,
                        func: FuncId::from_index(self.read_index(c.funcs)?),
                        args: self.read_args(c)?,
                    }
                }
                TAG_STMT_PRINT => {
                    let fmt = self.read_value_fmt(c.enums)?;
                    let newline = self.read_bool()?;
                    Stmt::Print {
                        fmt,
                        value: self.read_val(c)?,
                        newline,
                    }
                }
                TAG_STMT_LINE => Stmt::Line {
                    x1: self.read_val(c)?,
                    y1: self.read_val(c)?,
                    x2: self.read_val(c)?,
                    y2: self.read_val(c)?,
                },
                TAG_STMT_BACKGROUND => Stmt::Background {
                    color: self.read_val(c)?,
                },
                TAG_STMT_STROKE => Stmt::Stroke {
                    color: self.read_val(c)?,
                    width: self.read_val(c)?,
                },
                TAG_STMT_FILL => Stmt::Fill {
                    color: self.read_val(c)?,
                },
                TAG_STMT_CIRCLE => Stmt::Circle {
                    cx: self.read_val(c)?,
                    cy: self.read_val(c)?,
                    r: self.read_val(c)?,
                },
                TAG_STMT_POLYGON => Stmt::Polygon {
                    xs: self.read_array_ref(c)?,
                    ys: self.read_array_ref(c)?,
                },
                TAG_STMT_FRAME => Stmt::Frame {
                    ms: self.read_val(c)?,
                },
                TAG_STMT_WRITE_BIN => Stmt::WriteBin {
                    kind: self.read_tag(kava_vocab::BinWriteKind::from_tag)?,
                    value: self.read_val(c)?,
                },
                TAG_STMT_WRITE_FLUSH => Stmt::WriteFlush,
                _ => return Err(DecodeError { at_byte: tag_at }),
            };
            out.push(stmt);
        }
        Ok(out)
    }
}

pub(crate) fn decode(bytes: &[u8]) -> Result<LowerProgram, DecodeError> {
    const MAX_SLOTS: usize = 1_000_000;
    if bytes.len() < 4 || &bytes[0..4] != MAGIC {
        return Err(DecodeError { at_byte: 0 });
    }
    let mut reader = Reader { bytes, pos: 4 };
    if reader.byte()? != VERSION {
        return Err(DecodeError { at_byte: 4 });
    }
    let e_at = reader.pos;
    let enum_count = reader.read_count(8)?;
    if enum_count > MAX_SLOTS {
        return Err(DecodeError { at_byte: e_at });
    }
    let mut enum_tables = Vec::with_capacity(enum_count);
    for _ in 0..enum_count {
        let v_at = reader.pos;
        let vcount = reader.read_count(4)?;
        if vcount == 0 || vcount > 256 {
            return Err(DecodeError { at_byte: v_at });
        }
        let mut variants = Vec::with_capacity(vcount);
        let mut seen = BTreeSet::new();
        for _ in 0..vcount {
            let s_at = reader.pos;
            let slen = reader.read_count(1)?;
            if slen == 0 {
                return Err(DecodeError { at_byte: s_at });
            }
            let slice = reader.slice(slen)?;
            let name =
                String::from_utf8(slice.to_vec()).map_err(|_| DecodeError { at_byte: s_at })?;
            if !seen.insert(name.clone()) {
                return Err(DecodeError { at_byte: s_at });
            }
            variants.push(name);
        }
        enum_tables.push(variants);
    }
    let s_at = reader.pos;
    let string_count = reader.read_count(4)?;
    if string_count > MAX_SLOTS {
        return Err(DecodeError { at_byte: s_at });
    }
    let mut strings = Vec::with_capacity(string_count);
    for _ in 0..string_count {
        let lit_at = reader.pos;
        let slen = reader.read_count(1)?;
        let slice = reader.slice(slen)?;
        let text =
            String::from_utf8(slice.to_vec()).map_err(|_| DecodeError { at_byte: lit_at })?;
        strings.push(text);
    }
    let global_types = reader.read_scalar_types(MAX_SLOTS)?;
    let globals = global_types.len();
    let a_at = reader.pos;
    let arrays = reader.u32()? as usize;
    // Bound global array headers by input length so a tiny crafted .kvm
    // cannot force multi-megabyte allocations in `exec.rs`.
    if arrays > MAX_SLOTS || arrays > bytes.len() {
        return Err(DecodeError { at_byte: a_at });
    }
    let func_count = reader.read_count(24)?;
    let mut funcs = Vec::with_capacity(func_count);
    for _ in 0..func_count {
        let l_at = reader.pos;
        let local_types = reader.read_scalar_types(MAX_SLOTS)?;
        let locals = local_types.len();
        let ap_at = reader.pos;
        let array_params = reader.u32()? as usize;
        if array_params > MAX_SLOTS {
            return Err(DecodeError { at_byte: ap_at });
        }
        let value_types = reader.read_scalar_types(MAX_SLOTS)?;
        let values = value_types.len();
        let ret_tys = reader.read_scalar_types(MAX_SLOTS)?;
        let param_count = reader.read_count(5)?;
        if array_params > param_count {
            return Err(DecodeError { at_byte: ap_at });
        }
        let mut params = Vec::with_capacity(param_count);
        let mut seen_locals = vec![false; locals];
        let mut bound_arrays = vec![false; array_params];
        for _ in 0..param_count {
            let tag_at = reader.pos;
            match reader.byte()? {
                TAG_ARG_INT => {
                    let at = reader.pos;
                    let idx = reader.read_index(locals)?;
                    if seen_locals[idx] {
                        return Err(DecodeError { at_byte: at });
                    }
                    seen_locals[idx] = true;
                    params.push(ParamSlot::Scalar(LocalId::from_index(idx)));
                }
                TAG_ARG_ARRAY => {
                    let at = reader.pos;
                    let idx = reader.read_index(array_params)?;
                    if bound_arrays[idx] {
                        return Err(DecodeError { at_byte: at });
                    }
                    bound_arrays[idx] = true;
                    params.push(ParamSlot::Array(ArrayParamId::from_index(idx)));
                }
                _ => return Err(DecodeError { at_byte: tag_at }),
            }
        }
        if bound_arrays.iter().any(|&b| !b) {
            return Err(DecodeError { at_byte: l_at });
        }
        let c = Counts {
            enums: enum_count,
            strings: string_count,
            globals,
            arrays,
            funcs: func_count,
            locals,
            array_params,
            values,
        };
        let body = reader.read_stmts(c, 0)?;
        funcs.push(LowerFunc {
            params,
            local_types,
            array_param_count: array_params,
            ret_tys,
            value_types,
            body,
        });
    }
    let main_value_types = reader.read_scalar_types(MAX_SLOTS)?;
    let main_values = main_value_types.len();
    let main_c = Counts {
        enums: enum_count,
        strings: string_count,
        globals,
        arrays,
        funcs: func_count,
        locals: 0,
        array_params: 0,
        values: main_values,
    };
    let stmts = reader.read_stmts(main_c, 0)?;
    if reader.pos != bytes.len() {
        return Err(DecodeError {
            at_byte: reader.pos,
        });
    }
    let program = LowerProgram {
        enum_tables,
        strings,
        global_types,
        array_count: arrays,
        funcs,
        exports: Vec::new(),
        main_value_types,
        stmts,
    };
    validate_program(&program, bytes.len())?;
    Ok(program)
}
