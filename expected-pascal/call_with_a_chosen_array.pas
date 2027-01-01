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
  t5 := Int64($0000000000000001);
  if Equal_integer(t4, t5) then begin
    t6 := Int64($0000000000000000);
    t8 := t6;
  end else begin
    t7 := Int64($0000000000000001);
    t8 := t7;
  end;
  t9 := f0(t8);
  Print_signed_newline(t9);
end.
