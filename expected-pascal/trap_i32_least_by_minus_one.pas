program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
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
  t15: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000007FFFFFFF);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($000000007FFFFFFF);
  t3 := Subtract_narrow(t1, t2, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  t4 := Int64($0000000000000001);
  t5 := Subtract_narrow(t3, t4, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  g1 := t5;
  t6 := Int64($0000000000000000);
  g2 := t6;
  t7 := Int64($0000000000000000);
  t8 := Int64($0000000000000001);
  t9 := Subtract_narrow(t7, t8, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  g3 := t9;
  t10 := g1;
  t11 := g3;
  t12 := Remainder_signed(t10, t11, 'kava: division by zero'#10, 1);
  Print_signed_newline(t12);
  t13 := g1;
  t14 := g3;
  t15 := Divide_signed(t13, t14, Int64($FFFFFFFF80000000), 'kava: i32 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Print_signed_newline(t15);
end.
