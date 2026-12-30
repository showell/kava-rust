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
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  if Less_signed(t0, t1) then begin
    t2 := Int64($0000000000000000);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000001);
    t4 := t3;
  end;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := f0(t1);
  Print_signed_newline(t2);
  t3 := Int64($0000000000000002);
  t4 := f0(t3);
  Print_signed_newline(t4);
end.
