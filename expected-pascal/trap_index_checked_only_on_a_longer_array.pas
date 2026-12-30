program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(): Int64; forward;

function f0(): Int64;
var
  l0: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(Int64($0000000000000000), t0, 'kava: index out of bounds'#10, 1);
  l0 := t1;
  t2 := l0;
  t3 := Index(Int64($0000000000000001), t2, 'kava: index out of bounds'#10, 1);
  t4 := l0;
  t5 := Index(Int64($0000000000000002), t4, 'kava: index out of bounds'#10, 1);
  t6 := Add_i64(t3, t5, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t6;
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
  Size_array_table(3, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000002);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000002);
  t3 := Int64($0000000000000003);
  Make_array(1, 8, [t1, t2, t3], 'kava: out of memory'#10, 1);
  t4 := Int64($0000000000000001);
  t5 := Int64($0000000000000002);
  Make_array(2, 8, [t4, t5], 'kava: out of memory'#10, 1);
  t6 := Int64($0000000000000000);
  t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
  t8 := Index(Int64($0000000000000001), t7, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t8);
  t9 := f0();
  Print_signed_newline(t9);
end.
