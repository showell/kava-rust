program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($FFFFFFFF80000000);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000001);
  t4 := Subtract_narrow(t2, t3, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000000);
  t6 := Int64($FFFFFFFF80000000);
  t7 := Subtract_narrow(t5, t6, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  Print_signed_newline(t7);
end.
