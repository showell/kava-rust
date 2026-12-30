program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64; l0: Int64): Int64; forward;

function f0(a0: Int64; l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  t3 := Index(a0, t2, 'kava: index out of bounds'#10, 1);
  Leave_call;
  Result := t3;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  t2 := Int64($0000000000000003);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000000);
  t5 := f0(t3, t4);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000001);
  t8 := f0(t6, t7);
  Print_signed_newline(t8);
end.
