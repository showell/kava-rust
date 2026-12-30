program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
function f0(a0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(a0, t0, 'kava: index out of bounds'#10, 1);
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
  t7: Int64;
  t8: Int64;
  t9: Int64;
  t10: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000003);
  t3 := Int64($0000000000000004);
  Make_array(1, 8, [t2, t3], 'kava: out of memory'#10, 1);
  t4 := Int64($0000000000000002);
  g0 := t4;
  t5 := g0;
  t6 := Int64($0000000000000001);
  if Equal_integer(t5, t6) then begin
    t7 := Int64($0000000000000000);
    t9 := t7;
  end else begin
    t8 := Int64($0000000000000001);
    t9 := t8;
  end;
  t10 := f0(t9);
  Print_signed_newline(t10);
end.
