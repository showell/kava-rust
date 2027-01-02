use kava_lex::Position;
use kava_parse as parse;
use kava_vocab::ScalarType;

use crate::env::{ExprBuiltin, StmtBuiltin};
use crate::expr::{check_args, check_val};
use crate::generics::resolve_generic_call;
use crate::ir::{Stmt, ValueType};
use crate::methods::check_method_call_void;
use crate::refusal::Refusal;
use crate::scope::{ResolvedBinding, Symbol};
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
        let exports = match self.env().module_exports(mod_name) {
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
                    if let Some(origin) = info.readonly {
                        return Err(Refusal::MutateReadonlyArray {
                            origin,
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
                if self.env().resolve(mod_name).is_some() {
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
        let func_id = match exports.symbols.get(name).copied() {
            Some(Symbol::GenericFunc(gen_id)) => {
                resolve_generic_call(gen_id, &qname, space_args, args, name_at, &mut self.env())?
            }
            Some(Symbol::Func(func_id)) => {
                if !space_args.is_empty() {
                    return Err(Refusal::NotGeneric {
                        name: qname,
                        at: name_at,
                    });
                }
                func_id
            }
            Some(
                Symbol::Var(_)
                | Symbol::Record(_)
                | Symbol::GenericRecord(_)
                | Symbol::Enum(_)
                | Symbol::Space(_)
                | Symbol::Array(_)
                | Symbol::Module(_),
            ) => {
                return Err(Refusal::NotAFunction {
                    name: qname,
                    at: name_at,
                });
            }
            None => {
                return Err(exports.unknown_member(name, name_at));
            }
        };
        if self.tables.func_sigs.get(func_id).ret_ty.is_some() {
            return Err(Refusal::NonVoidAsStatement {
                name: qname,
                at: name_at,
            });
        }
        let checked_args = check_args(&qname, name_at, func_id, args, &mut self.env())?;
        Ok(Stmt::CallVoid {
            func: func_id,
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
        } else {
            let func_id = match self.env().resolve(name) {
                Some(ResolvedBinding::GenericFunc(gen_id)) => resolve_generic_call(
                    gen_id,
                    name,
                    space_args,
                    args,
                    name_at,
                    &mut self.env(),
                )?,
                Some(ResolvedBinding::Func(func_id)) => {
                    if !space_args.is_empty() {
                        return Err(Refusal::NotGeneric {
                            name: name.to_owned(),
                            at: name_at,
                        });
                    }
                    func_id
                }
                Some(
                    ResolvedBinding::Enum(_)
                    | ResolvedBinding::Record(_)
                    | ResolvedBinding::GenericRecord(_)
                    | ResolvedBinding::Space(_)
                    | ResolvedBinding::Var(_)
                    | ResolvedBinding::MatchBind { .. }
                    | ResolvedBinding::Array(_)
                    | ResolvedBinding::Module(_),
                )
                | None => {
                    return Err(Refusal::UnknownFunction {
                        name: name.to_owned(),
                        at: name_at,
                    });
                }
            };
            if self.tables.func_sigs.get(func_id).ret_ty.is_some() {
                return Err(Refusal::NonVoidAsStatement {
                    name: name.to_owned(),
                    at: name_at,
                });
            }
            let checked_args = check_args(name, name_at, func_id, args, &mut self.env())?;
            Ok(Stmt::CallVoid {
                func: func_id,
                args: checked_args,
            })
        }
    }
}
