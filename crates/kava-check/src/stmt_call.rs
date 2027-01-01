use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::ScalarType;

use crate::env::{expr_pos, ExprBuiltin, StmtBuiltin};
use crate::expr::{check_args, check_val};
use crate::generics::resolve_generic_call;
use crate::ir::{ArrayRef, Stmt, ValueType};
use crate::methods::check_method_call_void;
use crate::refusal::Refusal;
use crate::stmt::CheckCtx;

impl CheckCtx<'_> {
    pub(crate) fn check_qualified_call_stmt(
        &mut self,
        mod_name: &str,
        mod_at: Position,
        name: &str,
        name_at: Position,
        space_args: &[parse::SpaceRef],
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        let exports = match self.modules.get(mod_name) {
            Some(exports) => exports,
            None => {
                if matches!(self.env().lookup_var_ty(mod_name), Some(ValueType::Record(_))) {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: format!("{mod_name}.{name}"),
                            at: name_at,
                        });
                    }
                    let receiver = parse::Expr::Name(mod_name.to_owned(), mod_at);
                    return check_method_call_void(&receiver, name, name_at, args, &mut self.env());
                }
                if matches!(name, "push" | "pop" | "clear") {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: format!("{mod_name}.{name}"),
                            at: name_at,
                        });
                    }
                    let mut env = self.env();
                    let info = env.lookup_array(mod_name, mod_at)?;
                    if info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            name: mod_name.to_owned(),
                            at: mod_at,
                        });
                    }
                    return match name {
                        "push" => {
                            if args.len() != 1 {
                                return Err(Refusal::WrongArgumentCount {
                                    name: format!("{mod_name}.push"),
                                    expected: 1,
                                    found: args.len(),
                                    at: name_at,
                                });
                            }
                            let val = check_val(&args[0], info.elem_ty, &mut env)?;
                            Ok(Stmt::ArrayPush {
                                array: info.reference,
                                elem_ty: info.elem_ty,
                                value: val,
                            })
                        }
                        "pop" => {
                            if !args.is_empty() {
                                return Err(Refusal::WrongArgumentCount {
                                    name: format!("{mod_name}.pop"),
                                    expected: 0,
                                    found: args.len(),
                                    at: name_at,
                                });
                            }
                            Ok(Stmt::ArrayPop {
                                array: info.reference,
                                elem_ty: info.elem_ty,
                            })
                        }
                        _ => {
                            if !args.is_empty() {
                                return Err(Refusal::WrongArgumentCount {
                                    name: format!("{mod_name}.clear"),
                                    expected: 0,
                                    found: args.len(),
                                    at: name_at,
                                });
                            }
                            Ok(Stmt::ArrayClear {
                                array: info.reference,
                                elem_ty: info.elem_ty,
                            })
                        }
                    };
                }
                if self.arrays.contains_key(mod_name)
                    || self.vars.contains_key(mod_name)
                    || self.enums.contains_key(mod_name)
                    || self.records.contains_key(mod_name)
                    || self.generic_records.contains_key(mod_name)
                    || self.spaces.contains_key(mod_name)
                    || self.funcs.contains_key(mod_name)
                    || self.generic_funcs.contains_key(mod_name)
                {
                    return Err(Refusal::UnknownMember {
                        base: mod_name.to_owned(),
                        member: name.to_owned(),
                        at: name_at,
                    });
                }
                return Err(Refusal::UnknownModule {
                    name: mod_name.to_owned(),
                    at: mod_at,
                });
            }
        };
        exports.check_access(name, name_at)?;
        let qname = format!("{mod_name}.{name}");
        let sig = if let Some(&gen_id) = exports.generic_funcs.get(name) {
            resolve_generic_call(gen_id, &qname, space_args, args, name_at, &mut self.env())?
        } else if let Some(sig) = exports.funcs.get(name) {
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: qname,
                    at: name_at,
                });
            }
            sig.clone()
        } else if exports.vars.contains_key(name)
            || exports.records.contains_key(name)
            || exports.generic_records.contains_key(name)
            || exports.enums.contains_key(name)
            || exports.spaces.contains_key(name)
            || exports.arrays.contains_key(name)
        {
            return Err(Refusal::NotAFunction {
                name: qname,
                at: name_at,
            });
        } else {
            return Err(exports.unknown_member(name, name_at));
        };
        if sig.ret_ty.is_some() {
            return Err(Refusal::NonVoidAsStatement {
                name: qname,
                at: name_at,
            });
        }
        let checked_args = check_args(&qname, name_at, &sig, args, &mut self.env())?;
        Ok(Stmt::CallVoid {
            func: sig.id,
            args: checked_args,
        })
    }

    pub(crate) fn check_bare_call_stmt(
        &mut self,
        name: &str,
        name_at: Position,
        space_args: &[parse::SpaceRef],
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        if let Some(builtin) = StmtBuiltin::from_name(name) {
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            match builtin {
                StmtBuiltin::Line => {
                    if args.len() != 4 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 4,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let mut env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let x1 = check_val(&args[0], f64_ty, &mut env)?;
                    let y1 = check_val(&args[1], f64_ty, &mut env)?;
                    let x2 = check_val(&args[2], f64_ty, &mut env)?;
                    let y2 = check_val(&args[3], f64_ty, &mut env)?;
                    Ok(Stmt::Line { x1, y1, x2, y2 })
                }
                StmtBuiltin::Background => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let color = check_val(&args[0], ValueType::String, &mut self.env())?;
                    Ok(Stmt::Background { color })
                }
                StmtBuiltin::Stroke => {
                    if args.len() != 2 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 2,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let mut env = self.env();
                    let color = check_val(&args[0], ValueType::String, &mut env)?;
                    let width = check_val(&args[1], ValueType::Scalar(ScalarType::F64), &mut env)?;
                    Ok(Stmt::Stroke { color, width })
                }
                StmtBuiltin::Fill => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let color = check_val(&args[0], ValueType::String, &mut self.env())?;
                    Ok(Stmt::Fill { color })
                }
                StmtBuiltin::Circle => {
                    if args.len() != 3 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 3,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let mut env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let cx = check_val(&args[0], f64_ty, &mut env)?;
                    let cy = check_val(&args[1], f64_ty, &mut env)?;
                    let r = check_val(&args[2], f64_ty, &mut env)?;
                    Ok(Stmt::Circle { cx, cy, r })
                }
                StmtBuiltin::Polygon => {
                    if args.len() != 2 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 2,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let check_f64_arr = |arg: &parse::Expr| -> Result<ArrayRef, Refusal> {
                        let (info, at) = if let parse::Expr::Name(aname, at) = arg {
                            (env.lookup_array(aname, *at)?, *at)
                        } else if let parse::Expr::Field {
                            base,
                            member,
                            member_at,
                            ..
                        } = arg
                        {
                            if let parse::Expr::Name(mod_name, mod_at) = base.as_ref() {
                                (
                                    env.lookup_module_array(mod_name, *mod_at, member, *member_at)?,
                                    *member_at,
                                )
                            } else {
                                return Err(Refusal::ExpectedArray {
                                    name: "<expr>".to_owned(),
                                    at: expr_pos(arg),
                                });
                            }
                        } else {
                            return Err(Refusal::ExpectedArray {
                                name: "<expr>".to_owned(),
                                at: expr_pos(arg),
                            });
                        };
                        if info.elem_ty != f64_ty {
                            return Err(Refusal::ArrayElemMismatch {
                                expected: env.type_name(f64_ty),
                                found: env.type_name(info.elem_ty),
                                at,
                            });
                        }
                        Ok(info.reference)
                    };
                    let xs = check_f64_arr(&args[0])?;
                    let ys = check_f64_arr(&args[1])?;
                    Ok(Stmt::Polygon { xs, ys })
                }
                StmtBuiltin::Frame => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let ms =
                        check_val(&args[0], ValueType::Scalar(ScalarType::F64), &mut self.env())?;
                    Ok(Stmt::Frame { ms })
                }
                StmtBuiltin::WriteBin(kind) => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let value = check_val(
                        &args[0],
                        ValueType::Scalar(kind.expected_scalar_type()),
                        &mut self.env(),
                    )?;
                    Ok(Stmt::WriteBin { kind, value })
                }
                StmtBuiltin::WriteFlush => {
                    if !args.is_empty() {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 0,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    Ok(Stmt::WriteFlush)
                }
                StmtBuiltin::Fail => {
                    if args.len() != 1 {
                        return Err(Refusal::WrongArgumentCount {
                            name: name.to_owned(),
                            expected: 1,
                            found: args.len(),
                            at: name_at,
                        });
                    }
                    let msg = check_val(&args[0], ValueType::String, &mut self.env())?;
                    Ok(Stmt::Fail {
                        msg,
                        line: name_at.line,
                        column: name_at.column,
                    })
                }
            }
        } else if ExprBuiltin::from_name(name).is_some() {
            Err(Refusal::NonVoidAsStatement {
                name: name.to_owned(),
                at: name_at,
            })
        } else if let Some(&gen_id) = self.generic_funcs.get(name) {
            let sig =
                resolve_generic_call(gen_id, name, space_args, args, name_at, &mut self.env())?;
            if sig.ret_ty.is_some() {
                return Err(Refusal::NonVoidAsStatement {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            let checked_args = check_args(name, name_at, &sig, args, &mut self.env())?;
            Ok(Stmt::CallVoid {
                func: sig.id,
                args: checked_args,
            })
        } else {
            let sig = self
                .funcs
                .get(name)
                .cloned()
                .ok_or_else(|| Refusal::UnknownFunction {
                    name: name.to_owned(),
                    at: name_at,
                })?;
            if !space_args.is_empty() {
                return Err(Refusal::NotGeneric {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            if sig.ret_ty.is_some() {
                return Err(Refusal::NonVoidAsStatement {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            let checked_args = check_args(name, name_at, &sig, args, &mut self.env())?;
            Ok(Stmt::CallVoid {
                func: sig.id,
                args: checked_args,
            })
        }
    }
}
