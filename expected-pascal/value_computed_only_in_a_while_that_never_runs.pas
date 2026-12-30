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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(Int64($0000000000000000), t0, 'kava: index out of bounds'#10, 1);
  l1 := t1;
  t2 := Int64($0000000000000000);
  l2 := t2;
  t3 := Int64($0000000000000000);
  l3 := t3;
  while True do begin
    t4 := l3;
    t5 := l0;
    if not (Less_signed(t4, t5)) then Break;
    t6 := l2;
    t7 := l1;
    t8 := g0;
    t9 := Multiply_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    t10 := Add_i64(t6, t9, 'kava: i64 overflow'#10, 1);
    l2 := t10;
    t11 := l3;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    l3 := t13;
  end;
  t14 := l2;
  t15 := l1;
  t16 := g0;
  t17 := Multiply_i64(t15, t16, 'kava: i64 overflow'#10, 1);
  t18 := Add_i64(t14, t17, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t18;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000005);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000003);
  g0 := t1;
  t2 := Int64($0000000000000001);
  t3 := f0(t2);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000000);
  t5 := f0(t4);
  Print_signed_newline(t5);
end.
