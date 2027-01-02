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
  t6 := Int64($0000000000000001);
  t7 := Int64($0000000000000002);
  Make_array(0, 8, [t6, t7], 'kava: out of memory'#10, 1);
  t8 := Int64($0000000000000003);
  t9 := Int64($0000000000000004);
  Make_array(1, 8, [t8, t9], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000002);
  t1 := Int64($0000000000000001);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000000);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000001);
    t4 := t3;
  end;
  t5 := f0(t4);
  Print_signed_newline(t5);
end.
