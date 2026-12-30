program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  l8: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000064);
  l1 := t0;
  t1 := Int64($0000000000000000);
  l2 := t1;
  t2 := Int64($0000000000000000);
  l3 := t2;
  t3 := l0;
  l4 := t3;
  while True do begin
    t4 := l3;
    t5 := l4;
    if not (Less_signed(t4, t5)) then Break;
    t6 := l3;
    t7 := Int64($0000000000000002);
    t8 := Multiply_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l5 := t8;
    t9 := l5;
    l2 := t9;
    t10 := l1;
    t11 := l5;
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    l1 := t12;
    t13 := l3;
    t14 := Int64($0000000000000001);
    t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    l3 := t15;
  end;
  t16 := Int64($0000000000000000);
  l6 := t16;
  t17 := l0;
  l7 := t17;
  while True do begin
    t18 := l6;
    t19 := l7;
    if not (Less_signed(t18, t19)) then Break;
    t20 := l6;
    t21 := Int64($0000000000000003);
    t22 := Multiply_i64(t20, t21, 'kava: i64 overflow'#10, 1);
    l8 := t22;
    t23 := l1;
    t24 := l8;
    t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
    l1 := t25;
    t26 := l6;
    t27 := Int64($0000000000000001);
    t28 := Add_i64(t26, t27, 'kava: i64 overflow'#10, 1);
    l6 := t28;
  end;
  t29 := l2;
  Print_signed_newline(t29);
  t30 := l1;
  Print_signed_newline(t30);
  t31 := l1;
  t32 := l2;
  t33 := Add_i64(t31, t32, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t33;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000003);
  g0 := t0;
  t1 := Int64($0000000000000004);
  t2 := f0(t1);
  Print_signed_newline(t2);
end.
