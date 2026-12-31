program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
function f0(a0: Int64; l0: Int64; l1: Int64): Int64; forward;

function f0(a0: Int64; l0: Int64; l1: Int64): Int64;
var
  l2: Int64;
  l3: Int64;
  l4: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  l2 := t2;
  t3 := l1;
  t4 := Int64($0000000000000002);
  t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
  l3 := t5;
  t7 := Int64($0000000000000003);
  t8 := Add_i64(t2, t7, 'kava: i64 overflow'#10, 1);
  l4 := t8;
  Push(a0, 8, t5, 'kava: out of memory'#10, 1);
  Leave_call;
  Result := t8;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t1 := Int64($0000000000000002);
  g1 := t1;
  t2 := Int64($0000000000000003);
  g2 := t2;
  t3 := Int64($000000000000000A);
  g3 := t3;
  t4 := Int64($0000000000000014);
  g4 := t4;
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000000);
  t6 := Int64($000000000000000A);
  t7 := Int64($0000000000000014);
  t8 := f0(t5, t6, t7);
  Print_signed_newline(t8);
  t9 := Int64($0000000000000000);
  t10 := Index(Int64($0000000000000000), t9, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t10);
end.
