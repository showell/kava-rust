program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
var
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l2 := t0;
  t1 := l0;
  l3 := t1;
  while True do begin
    t2 := l3;
    t3 := Int64($0000000000000000);
    if not (Greater_signed(t2, t3)) then Break;
    t4 := l3;
    t5 := Int64($000000000000000A);
    t6 := Remainder_signed(t4, t5, 'kava: division by zero'#10, 1);
    l4 := t6;
    t7 := l2;
    t8 := l4;
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    l2 := t9;
    t10 := l3;
    t11 := Int64($000000000000000A);
    t12 := Divide_signed(t10, t11, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    l3 := t12;
  end;
  t13 := l1;
  l3 := t13;
  while True do begin
    t14 := l3;
    t15 := Int64($0000000000000000);
    if not (Greater_signed(t14, t15)) then Break;
    t16 := l3;
    t17 := Int64($000000000000000A);
    t18 := Remainder_signed(t16, t17, 'kava: division by zero'#10, 1);
    l5 := t18;
    t19 := l2;
    t20 := l5;
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    l2 := t21;
    t22 := l3;
    t23 := Int64($000000000000000A);
    t24 := Divide_signed(t22, t23, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    l3 := t24;
  end;
  t25 := l2;
  Leave_call;
  Result := t25;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  g0 := t0;
  t1 := Int64($00000000000004D2);
  t2 := Int64($0000000000000038);
  t3 := f0(t1, t2);
  g1 := t3;
  t4 := g1;
  Print_signed_newline(t4);
  t5 := Int64($0000000000000003);
  g2 := t5;
  while True do begin
    t6 := g2;
    t7 := Int64($0000000000000000);
    if not (Greater_signed(t6, t7)) then Break;
    t8 := g2;
    t9 := Int64($000000000000000A);
    t10 := Multiply_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    g3 := t10;
    t11 := g3;
    Print_signed_newline(t11);
    t12 := g2;
    t13 := Int64($0000000000000001);
    t14 := Subtract_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    g2 := t14;
  end;
end.
