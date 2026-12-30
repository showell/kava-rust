program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000007);
  g0 := t0;
  t1 := Int64($0000000000000009);
  g1 := t1;
  t2 := Int64($4004000000000000);
  g2 := t2;
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000007);
  t5 := Subtract_narrow(t3, t4, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000009);
  t8 := Subtract_i64(t6, t7, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t8);
  t9 := Int64($4004000000000000);
  t10 := Negate_f64(t9);
  Print_f64_newline(t10);
end.
