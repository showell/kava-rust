program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
function f0(l0: Int64): Int64; forward;
function f1(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  t2 := Remainder_signed(t0, t1, 'kava: division by zero'#10, 1);
  t3 := Int64($0000000000000000);
  if Equal_integer(t2, t3) then begin
    t4 := Int64($0000000000000001);
    t6 := t4;
  end else begin
    t5 := Int64($0000000000000000);
    t6 := t5;
  end;
  Leave_call;
  Result := t6;
  Exit;
end;

function f1(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Not_equal_integer(t0, t1) then begin
    t2 := l1;
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000000);
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Size_string_table(5);
  Set_string_lit(0, 'toggle records should differ');
  Set_string_lit(1, 'status enums should differ');
  Set_string_lit(2, '/');
  Set_string_lit(3, 'false');
  Set_string_lit(4, 'true');
  t50 := Int64($0000000000000001);
  t51 := Int64($0000000000000000);
  Make_array(0, 1, [t50, t51], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000001);
  Push(Int64($0000000000000000), 1, t0, 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000001);
  t3 := Index(Int64($0000000000000000), t2, 'kava: index out of bounds'#10, 1);
  t4 := Int64($0000000000000000);
  if Not_equal_integer(t3, t4) then begin
    t5 := Int64($0000000000000000);
    t7 := t5;
  end else begin
    t6 := Int64($0000000000000001);
    t7 := t6;
  end;
  Assign_index(Int64($0000000000000000), t1, t7, 'kava: index out of bounds'#10, 1);
  t8 := Int64($0000000000000001);
  g0 := t8;
  t9 := Int64($0000000000000000);
  g1 := t9;
  while True do begin
    t10 := g0;
    t11 := Int64($0000000000000000);
    if not (Not_equal_integer(t10, t11)) then Break;
    t12 := g1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    g1 := t14;
    t16 := Int64($0000000000000003);
    if Equal_integer(t14, t16) then begin
      t17 := Int64($0000000000000000);
      g0 := t17;
    end else begin
    end;
  end;
  t18 := Int64($0000000000000000);
  t19 := Index(Int64($0000000000000000), t18, 'kava: index out of bounds'#10, 1);
  t20 := Int64($0000000000000001);
  if not (Equal_integer(t19, t20)) then begin
    Diagnostic_text('kava: expect failed (line 37, column 1): got ');
    case t19 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t20 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t21 := Int64($0000000000000001);
  t22 := Index(Int64($0000000000000000), t21, 'kava: index out of bounds'#10, 1);
  t23 := Int64($0000000000000001);
  if not (Equal_integer(t22, t23)) then begin
    Diagnostic_text('kava: expect failed (line 38, column 1): got ');
    case t22 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t23 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t24 := Int64($0000000000000002);
  t25 := Index(Int64($0000000000000000), t24, 'kava: index out of bounds'#10, 1);
  t26 := Int64($0000000000000001);
  if not (Equal_integer(t25, t26)) then begin
    Diagnostic_text('kava: expect failed (line 39, column 1): got ');
    case t25 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t26 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t27 := Int64($0000000000000002);
  t28 := f0(t27);
  t29 := Int64($0000000000000003);
  t30 := f0(t29);
  t31 := Int64($0000000000000000);
  if Not_equal_integer(t30, t31) then begin
    t32 := Int64($0000000000000000);
    t34 := t32;
  end else begin
    t33 := Int64($0000000000000001);
    t34 := t33;
  end;
  t35 := f1(t28, t34);
  t36 := Int64($0000000000000001);
  if not (Equal_integer(t35, t36)) then begin
    Diagnostic_text('kava: expect failed (line 42, column 1): got ');
    case t35 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t36 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t37 := Int64($0000000000000001);
  t38 := (Int64($0000000000000003) + t37);
  t39 := Int64($0000000000000002);
  t40 := Concat_string(t38, t39, 'kava: out of memory'#10, 1);
  t41 := Int64($0000000000000000);
  t42 := (Int64($0000000000000003) + t41);
  t43 := Concat_string(t40, t42, 'kava: out of memory'#10, 1);
  g2 := t43;
  Print_string_newline(t43);
  t45 := Int64($0000000000000000);
  t46 := Index(Int64($0000000000000000), t45, 'kava: index out of bounds'#10, 1);
  case t46 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t47 := Int64($0000000000000000);
  case t47 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t48 := Int64($0000000000000001);
  case t48 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t49 := g1;
  Print_signed_newline(t49);
end.
