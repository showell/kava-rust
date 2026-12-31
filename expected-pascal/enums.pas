program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
  g5: Int64;
  g6: Int64;
function f0(l0: Int64): Int64; forward;
function f1(l0: Int64): Int64; forward;
function f2(a0: Int64): Int64; forward;
function f3(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t5 := Int64($0000000000000000);
  if Equal_integer(t0, t5) then begin
    t1 := Int64($0000000000000002);
    Leave_call;
    Result := t1;
    Exit;
  end else begin
    t4 := Int64($0000000000000001);
    if Equal_integer(t0, t4) then begin
      t2 := Int64($0000000000000000);
      Leave_call;
      Result := t2;
      Exit;
    end else begin
      t3 := Int64($0000000000000001);
      Leave_call;
      Result := t3;
      Exit;
    end;
  end;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t5 := Int64($0000000000000000);
  if Equal_integer(t0, t5) then begin
    t1 := Int64($000000000000000A);
    Leave_call;
    Result := t1;
    Exit;
  end else begin
    t4 := Int64($0000000000000001);
    if Equal_integer(t0, t4) then begin
      t2 := Int64($0000000000000014);
      Leave_call;
      Result := t2;
      Exit;
    end else begin
      t3 := Int64($000000000000001E);
      Leave_call;
      Result := t3;
      Exit;
    end;
  end;
end;

function f2(a0: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  t2 := Length(a0);
  l2 := t2;
  while True do begin
    t3 := l1;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    t7 := Int64($0000000000000002);
    if Equal_integer(t6, t7) then begin
      t8 := l0;
      t9 := Int64($0000000000000001);
      t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
      l0 := t10;
    end else begin
    end;
    t11 := l1;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    l1 := t13;
  end;
  t14 := l0;
  Leave_call;
  Result := t14;
  Exit;
end;

function f3(l0: Int64): Int64;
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
  t16: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_signed(t0, t1) then begin
    t2 := Int64($0000000000000001);
    Leave_call;
    Result := t2;
    Exit;
  end else begin
  end;
  t3 := Int64($0000000000000002);
  l1 := t3;
  while True do begin
    t4 := l1;
    t5 := l1;
    t6 := Multiply_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    t7 := l0;
    if not (Less_equal_signed(t6, t7)) then Break;
    t8 := l0;
    t9 := l1;
    t10 := Remainder_signed(t8, t9, 'kava: division by zero'#10, 1);
    t11 := Int64($0000000000000000);
    if Equal_integer(t10, t11) then begin
      t12 := Int64($0000000000000001);
      Leave_call;
      Result := t12;
      Exit;
    end else begin
    end;
    t13 := l1;
    t14 := Int64($0000000000000001);
    t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    l1 := t15;
  end;
  t16 := Int64($0000000000000000);
  Leave_call;
  Result := t16;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t2 := Int64($0000000000000000);
  if not (Equal_integer(t0, t2)) then begin
    Diagnostic_text('kava: expect failed (line 73, column 1): got ');
    case t0 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Yellow');
      2: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(', expected == ');
    case t2 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Yellow');
      2: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($0000000000000002);
  if not (Not_equal_integer(t0, t4)) then begin
    Diagnostic_text('kava: expect failed (line 74, column 1): got ');
    case t0 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Yellow');
      2: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(', expected != ');
    case t4 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Yellow');
      2: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  case t0 of
    0: Write('Light.Red');
    1: Write('Light.Yellow');
    2: Write('Light.Green');
  end;
  t7 := f0(t0);
  case t7 of
    0: WriteLn('Light.Red');
    1: WriteLn('Light.Yellow');
    2: WriteLn('Light.Green');
  end;
  t8 := g0;
  t9 := f0(t8);
  g0 := t9;
  case t9 of
    0: WriteLn('Light.Red');
    1: WriteLn('Light.Yellow');
    2: WriteLn('Light.Green');
  end;
  t12 := f1(t9);
  Print_signed_newline(t12);
  t13 := g0;
  t14 := f0(t13);
  g0 := t14;
  case t14 of
    0: WriteLn('Light.Red');
    1: WriteLn('Light.Yellow');
    2: WriteLn('Light.Green');
  end;
  t17 := f1(t14);
  Print_signed_newline(t17);
  t18 := g0;
  t19 := f1(t18);
  t20 := Int64($0000000000000014);
  if Equal_integer(t19, t20) then begin
    t21 := Int64($0000000000000002);
    t23 := t21;
  end else begin
    t22 := Int64($0000000000000000);
    t23 := t22;
  end;
  g1 := t23;
  case t23 of
    0: WriteLn('Light.Red');
    1: WriteLn('Light.Yellow');
    2: WriteLn('Light.Green');
  end;
  t25 := Int64($0000000000000000);
  g2 := t25;
  case t25 of
    0: WriteLn('Paint.Red');
    1: WriteLn('Paint.Blue');
  end;
  t27 := Int64($0000000000000000);
  t28 := Int64($0000000000000002);
  Make_array(0, 1, [t27, t28], 'kava: out of memory'#10, 1);
  t29 := Int64($0000000000000001);
  Push(Int64($0000000000000000), 1, t29, 'kava: out of memory'#10, 1);
  t30 := Int64($0000000000000002);
  Push(Int64($0000000000000000), 1, t30, 'kava: out of memory'#10, 1);
  t31 := Int64($0000000000000000);
  t32 := Int64($0000000000000002);
  Assign_index(Int64($0000000000000000), t31, t32, 'kava: index out of bounds'#10, 1);
  t33 := Int64($0000000000000000);
  t34 := f2(t33);
  Print_signed_newline(t34);
  t35 := Int64($0000000000000000);
  g3 := t35;
  t36 := Length(Int64($0000000000000000));
  g6 := t36;
  while True do begin
    t37 := g3;
    if not (Less_signed(t37, t36)) then Break;
    t39 := g3;
    t40 := Index(Int64($0000000000000000), t39, 'kava: index out of bounds'#10, 1);
    case t40 of
      0: WriteLn('Light.Red');
      1: WriteLn('Light.Yellow');
      2: WriteLn('Light.Green');
    end;
    t41 := g3;
    t42 := Int64($0000000000000001);
    t43 := Add_i64(t41, t42, 'kava: i64 overflow'#10, 1);
    g3 := t43;
  end;
  t44 := Int64($0000000000000007);
  g4 := t44;
  t45 := Int64($0000000000000009);
  g5 := t45;
  t47 := f3(t44);
  case t47 of
    0: WriteLn('Primality.Prime');
    1: WriteLn('Primality.Composite');
  end;
  t48 := g5;
  t49 := f3(t48);
  case t49 of
    0: WriteLn('Primality.Prime');
    1: WriteLn('Primality.Composite');
  end;
end.
