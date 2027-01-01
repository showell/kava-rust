program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
procedure f0(l0: Int64); forward;
function f1(l0: Int64): Int64; forward;
function f2(a0: Int64; l0: Int64): Int64; forward;

procedure f0(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  Leave_call;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := l0;
  Leave_call;
  Result := t1;
  Exit;
end;

function f2(a0: Int64; l0: Int64): Int64;
var
  l1: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
  t8: Int64;
  t9: Int64;
  t10: Int64;
  t11: Int64;
  t12: Int64;
  t13: Int64;
  t14: Int64;
  t15: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := Length(a0);
    if Less_signed(t1, t2) then begin
      t3 := l1;
      t4 := Index(a0, t3, 'kava: index out of bounds'#10, 1);
      t5 := l0;
      if Not_equal_integer(t4, t5) then begin
        t6 := Int64($0000000000000001);
        t8 := t6;
      end else begin
        t7 := Int64($0000000000000000);
        t8 := t7;
      end;
      t10 := t8;
    end else begin
      t9 := Int64($0000000000000000);
      t10 := t9;
    end;
    t11 := Int64($0000000000000000);
    if not (Not_equal_integer(t10, t11)) then Break;
    t12 := l1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    l1 := t14;
  end;
  t15 := l1;
  Leave_call;
  Result := t15;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
  t8: Int64;
  t9: Int64;
  t10: Int64;
  t11: Int64;
  t12: Int64;
  t13: Int64;
  t14: Int64;
  t15: Int64;
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
  t20: Int64;
  t21: Int64;
  t22: Int64;
  t23: Int64;
  t24: Int64;
  t25: Int64;
  t26: Int64;
  t27: Int64;
  t28: Int64;
  t29: Int64;
  t30: Int64;
  t31: Int64;
  t32: Int64;
  t33: Int64;
  t34: Int64;
  t35: Int64;
  t36: Int64;
  t37: Int64;
  t38: Int64;
  t39: Int64;
  t40: Int64;
  t41: Int64;
  t42: Int64;
  t43: Int64;
  t44: Int64;
  t45: Int64;
  t46: Int64;
  t47: Int64;
  t48: Int64;
  t49: Int64;
  t50: Int64;
  t51: Int64;
  t52: Int64;
  t53: Int64;
  t54: Int64;
  t55: Int64;
  t56: Int64;
  t57: Int64;
  t58: Int64;
  t59: Int64;
  t60: Int64;
  t61: Int64;
  t62: Int64;
  t63: Int64;
  t64: Int64;
  t65: Int64;
  t66: Int64;
  t67: Int64;
  t68: Int64;
  t69: Int64;
  t70: Int64;
  t71: Int64;
  t72: Int64;
  t73: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000065);
  f0(t0);
  t1 := Int64($0000000000000066);
  f0(t1);
  t2 := Int64($0000000000000067);
  f0(t2);
  t3 := Int64($00000000000000C9);
  f0(t3);
  t4 := Int64($00000000000000CA);
  f0(t4);
  t5 := Int64($00000000000000CB);
  Print_signed_newline(t5);
  t6 := Int64($00000000000000CC);
  Print_signed_newline(t6);
  t7 := Int64($000000000000012D);
  f0(t7);
  t8 := Int64($0000000000000001);
  t9 := Int64($0000000000000001);
  if Equal_integer(t8, t9) then begin
    t10 := Int64($0000000000000003);
    t11 := f1(t10);
    t12 := Int64($0000000000000003);
    if Equal_integer(t11, t12) then begin
      t13 := Int64($0000000000000001);
      t15 := t13;
    end else begin
      t14 := Int64($0000000000000000);
      t15 := t14;
    end;
    t17 := t15;
  end else begin
    t16 := Int64($0000000000000000);
    t17 := t16;
  end;
  t18 := Int64($0000000000000000);
  if Not_equal_integer(t17, t18) then begin
    t19 := Int64($000000000000012E);
    f0(t19);
  end else begin
  end;
  t20 := Int64($0000000000000000);
  t21 := Int64($0000000000000001);
  if Equal_integer(t20, t21) then begin
    t22 := Int64($0000000000000001);
    t29 := t22;
  end else begin
    t23 := Int64($000000000000000A);
    t24 := f1(t23);
    t25 := Int64($000000000000000A);
    if Equal_integer(t24, t25) then begin
      t26 := Int64($0000000000000001);
      t28 := t26;
    end else begin
      t27 := Int64($0000000000000000);
      t28 := t27;
    end;
    t29 := t28;
  end;
  t30 := Int64($0000000000000000);
  if Not_equal_integer(t29, t30) then begin
    t31 := Int64($000000000000012F);
    f0(t31);
  end else begin
  end;
  t32 := Length(Int64($0000000000000000));
  Print_signed_newline(t32);
  t33 := Int64($0000000000000000);
  t34 := Index(Int64($0000000000000000), t33, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t34);
  t35 := Int64($0000000000000001);
  t36 := Index(Int64($0000000000000000), t35, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t36);
  t37 := Int64($0000000000000004);
  t38 := Int64($0000000000000008);
  t39 := Int64($000000000000000F);
  t40 := Int64($0000000000000010);
  t41 := Int64($0000000000000017);
  t42 := Int64($000000000000002A);
  Make_array(1, 8, [t37, t38, t39, t40, t41, t42], 'kava: out of memory'#10, 1);
  t43 := Int64($0000000000000001);
  t44 := Int64($0000000000000010);
  t45 := f2(t43, t44);
  Print_signed_newline(t45);
  t46 := Int64($0000000000000001);
  t47 := Int64($000000000000005A);
  t48 := f2(t46, t47);
  Print_signed_newline(t48);
  t49 := Int64($0000000000000000);
  t50 := Int64($0000000000000000);
  t51 := Divide_f64(t49, t50);
  g0 := t51;
  t53 := Int64($3FF0000000000000);
  if Less_f64(t51, t53) then begin
    t54 := Int64($0000000000000001);
    t56 := t54;
  end else begin
    t55 := Int64($0000000000000000);
    t56 := t55;
  end;
  t57 := Int64($0000000000000000);
  if Equal_integer(t56, t57) then begin
    t58 := Int64($0000000000000191);
    f0(t58);
  end else begin
  end;
  t59 := g0;
  t60 := g0;
  if Equal_f64(t59, t60) then begin
    t61 := Int64($0000000000000001);
    t63 := t61;
  end else begin
    t62 := Int64($0000000000000000);
    t63 := t62;
  end;
  t64 := Int64($0000000000000000);
  if Equal_integer(t63, t64) then begin
    t65 := Int64($0000000000000192);
    f0(t65);
  end else begin
  end;
  t66 := g0;
  t67 := g0;
  if Not_equal_f64(t66, t67) then begin
    t68 := Int64($0000000000000001);
    t70 := t68;
  end else begin
    t69 := Int64($0000000000000000);
    t70 := t69;
  end;
  t71 := Int64($0000000000000000);
  if Equal_integer(t70, t71) then begin
    t72 := Int64($00000000000003E7);
    f0(t72);
  end else begin
    t73 := Int64($0000000000000193);
    f0(t73);
  end;
end.
