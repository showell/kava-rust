program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  t1 := l0;
  Leave_call;
  Result := t1;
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
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($7FFFFFFFFFFFFFFF);
  t1 := Int64($0000000000000001);
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  t3 := Int64($0000000000000001);
  t4 := f0(t3);
  t5 := Add_i64(t2, t4, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t5);
end.
