program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  t6: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000001);
  if Equal_integer(t1, t2) then begin
    t3 := Int64($0000000000000002);
    t6 := t3;
  end else begin
    t4 := Int64($0000000000000009);
    t5 := f0(t4);
    t6 := t5;
  end;
  Print_signed_newline(t6);
end.
