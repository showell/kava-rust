program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
  t11: Int64;
  t12: Int64;
  t13: Int64;
  t14: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($000000000000000A);
  t3 := Int64($0000000000000014);
  t4 := Int64($000000000000001E);
  Make_array(1, 8, [t2, t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000001);
  g0 := t5;
  t6 := Int64($0000000000000002);
  g1 := t6;
  t7 := Int64($0000000000000000);
  t8 := f0(t7);
  Print_signed_newline(t8);
  t9 := g0;
  t10 := g1;
  if Less_signed(t9, t10) then begin
    t11 := Int64($0000000000000001);
    t13 := t11;
  end else begin
    t12 := Int64($0000000000000000);
    t13 := t12;
  end;
  t14 := f0(t13);
  Print_signed_newline(t14);
end.
