program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
  l6: Int64;
  l7: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := l0;
  t2 := Int64($0000000000000000);
  if Greater_signed(t1, t2) then begin
    t3 := Int64($0000000000000000);
    l2 := t3;
    t4 := l0;
    l3 := t4;
    while True do begin
      t5 := l2;
      t6 := l3;
      if not (Less_signed(t5, t6)) then Break;
      t7 := l2;
      t8 := l2;
      t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
      l4 := t9;
      t10 := l1;
      t11 := l4;
      t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      l1 := t12;
      t13 := l2;
      t14 := Int64($0000000000000001);
      t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
      l2 := t15;
    end;
  end else begin
    t16 := l0;
    l5 := t16;
    t17 := Int64($0000000000000000);
    l6 := t17;
    while True do begin
      t18 := l5;
      t19 := l6;
      if not (Less_signed(t18, t19)) then Break;
      t20 := l1;
      t21 := l5;
      t22 := Subtract_i64(t20, t21, 'kava: i64 overflow'#10, 1);
      l1 := t22;
      t23 := l5;
      t24 := Int64($0000000000000001);
      t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
      l5 := t25;
    end;
  end;
  t26 := l1;
  l7 := t26;
  t27 := l7;
  Leave_call;
  Result := t27;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000003);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000002);
  if Less_signed(t3, t4) then begin
    t5 := Int64($0000000000000000);
    g3 := t5;
    t6 := Int64($0000000000000003);
    g4 := t6;
    while True do begin
      t7 := g3;
      t8 := g4;
      if not (Less_signed(t7, t8)) then Break;
      t9 := g3;
      Print_signed_newline(t9);
      t10 := g3;
      t11 := Int64($0000000000000001);
      t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      g3 := t12;
    end;
  end else begin
    t13 := Int64($0000000000000001);
    Print_signed_newline(t13);
  end;
  t14 := Int64($0000000000000001);
  t15 := Int64($0000000000000002);
  if Greater_signed(t14, t15) then begin
    t16 := Int64($0000000000000001);
    Print_signed_newline(t16);
  end else begin
    while True do begin
      t17 := g2;
      t18 := Int64($0000000000000003);
      if not (Less_signed(t17, t18)) then Break;
      t19 := g2;
      Print_signed_newline(t19);
      t20 := g2;
      t21 := Int64($0000000000000001);
      t22 := Add_i64(t20, t21, 'kava: i64 overflow'#10, 1);
      g2 := t22;
    end;
  end;
  t23 := g2;
  Print_signed_newline(t23);
  t24 := Int64($0000000000000003);
  t25 := f0(t24);
  Print_signed_newline(t25);
  t26 := Int64($FFFFFFFFFFFFFFFE);
  t27 := f0(t26);
  Print_signed_newline(t27);
end.
