program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t8 := Int64($0000000000000001);
  t9 := Int64($0000000000000002);
  Make_array(0, 8, [t8, t9], 'kava: out of memory'#10, 1);
  t10 := Int64($000000000000000A);
  t11 := Int64($0000000000000014);
  t12 := Int64($000000000000001E);
  Make_array(1, 8, [t10, t11, t12], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := f0(t0);
  Print_signed_newline(t1);
  t2 := Int64($0000000000000001);
  t3 := Int64($0000000000000002);
  if Less_signed(t2, t3) then begin
    t4 := Int64($0000000000000001);
    t6 := t4;
  end else begin
    t5 := Int64($0000000000000000);
    t6 := t5;
  end;
  t7 := f0(t6);
  Print_signed_newline(t7);
end.
