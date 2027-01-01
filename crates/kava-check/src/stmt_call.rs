use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::ScalarType;

use crate::env::{expr_pos, ExprBuiltin, StmtBuiltin};
use crate::expr::{check_args, check_val};
use crate::ir::{ArrayRef, Stmt, ValueType};
use crate::refusal::Refusal;
use crate::stmt::CheckCtx;

impl CheckCtx<'_> {
    pub(crate) fn check_qualified_call_stmt(
        &mut self,
        mod_name: &str,
        mod_at: Position,
        name: &str,
        name_at: Position,
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        let exports = match self.modules.get(mod_name) {
            Some(exports) => exports,
            None => {
                if self.arrays.contains_key(mod_name)
                    || self.vars.contains_key(mod_name)
                    || self.enums.contains_key(mod_name)
                    || self.records.contains_key(mod_name)
                    || self.spaces.contains_key(mod_name)
                    || self.funcs.contains_key(mod_name)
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
        exports.check_access(mod_name, name, name_at)?;
        let sig = match exports.funcs.get(name) {
            Some(sig) => sig,
            None if exports.vars.contains_key(name)
                || exports.records.contains_key(name)
                || exports.enums.contains_key(name)
                || exports.spaces.contains_key(name)
                || exports.arrays.contains_key(name) =>
            {
                return Err(Refusal::NotAFunction {
                    name: format!("{mod_name}.{name}"),
                    at: name_at,
                });
            }
            None => {
                return Err(Refusal::UnknownModuleMember {
                    module: mod_name.to_owned(),
                    member: name.to_owned(),
                    at: name_at,
                });
            }
        };
        let qname = format!("{mod_name}.{name}");
        if sig.ret_ty.is_some() {
            return Err(Refusal::NonVoidAsStatement {
                name: qname,
                at: name_at,
            });
        }
        let checked_args = check_args(&qname, name_at, sig, args, self.env())?;
        Ok(Stmt::CallVoid {
            func: sig.id,
            args: checked_args,
        })
    }

    pub(crate) fn check_bare_call_stmt(
        &mut self,
        name: &str,
        name_at: Position,
        args: &[parse::Expr],
    ) -> Result<Stmt, Refusal> {
        if let Some(builtin) = StmtBuiltin::from_name(name) {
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
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let x1 = check_val(&args[0], f64_ty, env)?;
                    let y1 = check_val(&args[1], f64_ty, env)?;
                    let x2 = check_val(&args[2], f64_ty, env)?;
                    let y2 = check_val(&args[3], f64_ty, env)?;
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
                    let color = check_val(&args[0], ValueType::String, self.env())?;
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
                    let env = self.env();
                    let color = check_val(&args[0], ValueType::String, env)?;
                    let width = check_val(&args[1], ValueType::Scalar(ScalarType::F64), env)?;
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
                    let color = check_val(&args[0], ValueType::String, self.env())?;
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
                    let env = self.env();
                    let f64_ty = ValueType::Scalar(ScalarType::F64);
                    let cx = check_val(&args[0], f64_ty, env)?;
                    let cy = check_val(&args[1], f64_ty, env)?;
                    let r = check_val(&args[2], f64_ty, env)?;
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
                        check_val(&args[0], ValueType::Scalar(ScalarType::F64), self.env())?;
                    Ok(Stmt::Frame { ms })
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
                    let msg = check_val(&args[0], ValueType::String, self.env())?;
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
        } else {
            let sig = self.funcs.get(name).ok_or_else(|| Refusal::UnknownFunction {
                name: name.to_owned(),
                at: name_at,
            })?;
            if sig.ret_ty.is_some() {
                return Err(Refusal::NonVoidAsStatement {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            let checked_args = check_args(name, name_at, sig, args, self.env())?;
            Ok(Stmt::CallVoid {
                func: sig.id,
                args: checked_args,
            })
        }
    }
}
