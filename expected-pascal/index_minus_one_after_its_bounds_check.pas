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
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Index(a0, t0, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t1);
  t2 := l0;
  t3 := Int64($0000000000000001);
  t4 := Subtract_i64(t2, t3, 'kava: i64 overflow'#10, 1);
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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000005);
  t1 := Int64($0000000000000006);
  t2 := Int64($0000000000000007);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000002);
  Make_array(1, 8, [t3], 'kava: out of memory'#10, 1);
  t4 := Int64($0000000000000000);
  t5 := Int64($0000000000000000);
  t6 := Index(Int64($0000000000000001), t5, 'kava: index out of bounds'#10, 1);
  t7 := f0(t4, t6);
  Print_signed_newline(t7);
end.
