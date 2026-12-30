program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Leave_call;
  Result := t0;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($00000000000000FF);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($00000000000000FF);
  t3 := Int64($0000000000000000);
  t4 := f0(t2, t3);
  Print_unsigned_newline(t4);
  t5 := Int64($00000000000000FF);
  t6 := Int64($0000000000000001);
  t7 := Add_narrow(t5, t6, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t8 := Int64($00000000000000FF);
  t9 := Int64($0000000000000000);
  t10 := Divide_unsigned(t8, t9, 'kava: division by zero'#10, 1);
  t11 := f0(t7, t10);
  Print_unsigned_newline(t11);
end.
