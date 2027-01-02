program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(): Int64; forward;

function f0(): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000007);
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000008);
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t8 := Int64($0000000000000001);
  Make_array(0, 8, [t8], 'kava: out of memory'#10, 1);
  t0 := f0();
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := Length(Int64($0000000000000000));
  Print_signed_newline(t1);
  t2 := Int64($0000000000000000);
  t3 := Index(Int64($0000000000000000), t2, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000001);
  t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000002);
  t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t7);
end.
