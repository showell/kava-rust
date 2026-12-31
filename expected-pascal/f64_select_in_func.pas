program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(l0: Int64; l1: Int64; l2: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64; l2: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Greater_signed(t0, t1) then begin
    t2 := l1;
    t4 := t2;
  end else begin
    t3 := l2;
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
  t5: Int64;
  t6: Int64;
  t7: Int64;
  t8: Int64;
  t9: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($400C000000000000);
  g0 := t0;
  t1 := Int64($BFF4000000000000);
  g1 := t1;
  t2 := Int64($0000000000000001);
  t3 := Int64($400C000000000000);
  t4 := Int64($BFF4000000000000);
  t5 := f0(t2, t3, t4);
  Print_f64_newline(t5);
  t6 := Int64($0000000000000000);
  t7 := Int64($400C000000000000);
  t8 := Int64($BFF4000000000000);
  t9 := f0(t6, t7, t8);
  Print_f64_newline(t9);
end.
