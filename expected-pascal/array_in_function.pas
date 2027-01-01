program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(): Int64; forward;

function f0(): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000001);
  Clear(Int64($0000000000000000), 8);
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  t2 := Index(Int64($0000000000000000), t1, 'kava: index out of bounds'#10, 1);
  Clear(Int64($0000000000000000), 8);
  Leave_call;
  Result := t2;
  Exit;
end;

var
  t0: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t0 := f0();
  Print_signed_newline(t0);
end.
