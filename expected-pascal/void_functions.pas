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
procedure f0(l0: Int64); forward;
procedure f1(l0: Int64); forward;
procedure f2(); forward;
procedure f3(l0: Int64); forward;
function f4(l0: Int64): Int64; forward;
procedure f5(l0: Int64; l1: Int64); forward;
procedure f6(l0: Int64); forward;
procedure f7(l0: Int64); forward;

procedure f0(l0: Int64);
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_unsigned_newline(t0);
  t1 := l0;
  Print_unsigned_newline(t1);
  Leave_call;
end;

procedure f1(l0: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := Int64($0000000000000000);
    if not (Greater_unsigned(t1, t2)) then Break;
    t3 := l1;
    Print_unsigned_newline(t3);
    t4 := l1;
    t5 := Int64($0000000000000002);
    if Equal_integer(t4, t5) then begin
      Leave_call;
      Exit;
    end else begin
    end;
    t6 := l1;
    t7 := Int64($0000000000000001);
    t8 := Subtract_narrow(t6, t7, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    l1 := t8;
  end;
  Leave_call;
end;

procedure f2();
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  Leave_call;
end;

procedure f3(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  Leave_call;
  Exit;
  Leave_call;
end;

function f4(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_u64(t0, t1, 'kava: u64 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

procedure f5(l0: Int64; l1: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l1;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    Leave_call;
    Exit;
  end else begin
  end;
  t2 := l0;
  t3 := f4(t2);
  Print_unsigned_newline(t3);
  t4 := l0;
  t5 := f4(t4);
  t6 := l1;
  t7 := Int64($0000000000000001);
  t8 := Subtract_narrow(t6, t7, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  f5(t5, t8);
  Leave_call;
end;

procedure f6(l0: Int64);
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    Leave_call;
    Exit;
  end else begin
  end;
  Leave_call;
end;

procedure f7(l0: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($00000000EE6B2800);
  if not (Less_unsigned(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 39, column 3): got ');
    Diagnostic_unsigned(t0);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := l0;
  Print_unsigned_newline(t2);
  Leave_call;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000007);
  f0(t0);
  t1 := Int64($0000000000000005);
  f1(t1);
  f2();
  t2 := Int64($0000000000000000);
  g0 := t2;
  t3 := Int64($0000000000000001);
  g1 := t3;
  t4 := g0;
  t5 := g1;
  t6 := Subtract_i64(t4, t5, 'kava: i64 overflow'#10, 1);
  g2 := t6;
  t7 := g2;
  f3(t7);
  t8 := Int64($0000000000000001);
  t9 := Int64($0000000000000003);
  f5(t8, t9);
  t10 := Int64($0000000000000000);
  g3 := t10;
  t11 := Int64($0000000000000003);
  g4 := t11;
  while True do begin
    t12 := g3;
    t13 := g4;
    if not (Less_unsigned(t12, t13)) then Break;
    t14 := g3;
    t15 := Int64($0000000000000001);
    if Equal_integer(t14, t15) then begin
      t16 := Int64($00000000EE6B27FF);
      f7(t16);
    end else begin
      f2();
    end;
    t17 := g3;
    t18 := Int64($0000000000000001);
    t19 := Add_narrow(t17, t18, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    g3 := t19;
  end;
  t20 := Int64($0000000000000000);
  g5 := t20;
  t21 := Int64($00000000000007D0);
  g6 := t21;
  while True do begin
    t22 := g5;
    t23 := g6;
    if not (Less_unsigned(t22, t23)) then Break;
    t24 := g5;
    t25 := Int64($0000000000000002);
    t26 := Remainder_unsigned(t24, t25, 'kava: division by zero'#10, 1);
    f6(t26);
    t27 := g5;
    t28 := Int64($0000000000000001);
    t29 := Add_u64(t27, t28, 'kava: u64 overflow'#10, 1);
    g5 := t29;
  end;
  t30 := g5;
  Print_unsigned_newline(t30);
end.
