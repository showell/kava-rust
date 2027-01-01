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
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000000);
  Make_array(0, 1, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000001);
  Push(Int64($0000000000000000), 1, t2, 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000001);
  t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
  t6 := Int64($0000000000000000);
  if Not_equal_integer(t5, t6) then begin
    t7 := Int64($0000000000000000);
    t9 := t7;
  end else begin
    t8 := Int64($0000000000000001);
    t9 := t8;
  end;
  Assign_index(Int64($0000000000000000), t3, t9, 'kava: index out of bounds'#10, 1);
  t10 := Int64($0000000000000001);
  g0 := t10;
  t11 := Int64($0000000000000000);
  g1 := t11;
  while True do begin
    t12 := g0;
    t13 := Int64($0000000000000000);
    if not (Not_equal_integer(t12, t13)) then Break;
    t14 := g1;
    t15 := Int64($0000000000000001);
    t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
    g1 := t16;
    t18 := Int64($0000000000000003);
    if Equal_integer(t16, t18) then begin
      t19 := Int64($0000000000000000);
      g0 := t19;
    end else begin
    end;
  end;
  t20 := Int64($0000000000000000);
  t21 := Index(Int64($0000000000000000), t20, 'kava: index out of bounds'#10, 1);
  t22 := Int64($0000000000000001);
  if not (Equal_integer(t21, t22)) then begin
    Diagnostic_text('kava: expect failed (line 37, column 1): got ');
    case t21 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t22 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t23 := Int64($0000000000000001);
  t24 := Index(Int64($0000000000000000), t23, 'kava: index out of bounds'#10, 1);
  t25 := Int64($0000000000000001);
  if not (Equal_integer(t24, t25)) then begin
    Diagnostic_text('kava: expect failed (line 38, column 1): got ');
    case t24 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t25 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := Int64($0000000000000002);
  t27 := Index(Int64($0000000000000000), t26, 'kava: index out of bounds'#10, 1);
  t28 := Int64($0000000000000001);
  if not (Equal_integer(t27, t28)) then begin
    Diagnostic_text('kava: expect failed (line 39, column 1): got ');
    case t27 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t28 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t29 := Int64($0000000000000002);
  t30 := f0(t29);
  t31 := Int64($0000000000000003);
  t32 := f0(t31);
  t33 := Int64($0000000000000000);
  if Not_equal_integer(t32, t33) then begin
    t34 := Int64($0000000000000000);
    t36 := t34;
  end else begin
    t35 := Int64($0000000000000001);
    t36 := t35;
  end;
  t37 := f1(t30, t36);
  t38 := Int64($0000000000000001);
  if not (Equal_integer(t37, t38)) then begin
    Diagnostic_text('kava: expect failed (line 42, column 1): got ');
    case t37 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t38 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t39 := Int64($0000000000000001);
  t40 := (Int64($0000000000000003) + t39);
  t41 := Int64($0000000000000002);
  t42 := Concat_string(t40, t41, 'kava: out of memory'#10, 1);
  t43 := Int64($0000000000000000);
  t44 := (Int64($0000000000000003) + t43);
  t45 := Concat_string(t42, t44, 'kava: out of memory'#10, 1);
  g2 := t45;
  Print_string_newline(t45);
  t47 := Int64($0000000000000000);
  t48 := Index(Int64($0000000000000000), t47, 'kava: index out of bounds'#10, 1);
  case t48 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t49 := Int64($0000000000000000);
  case t49 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t50 := Int64($0000000000000001);
  case t50 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t51 := g1;
  Print_signed_newline(t51);
end.
