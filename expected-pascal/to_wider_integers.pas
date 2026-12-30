program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
  t0 := Int64($00000000000000FF);
  g0 := t0;
  t1 := Int64($00000000FFFFFFFF);
  g1 := t1;
  t2 := Int64($000000007FFFFFFF);
  g2 := t2;
  t3 := Int64($FFFFFFFF80000000);
  g3 := t3;
  t4 := Int64($00000000000000FF);
  Print_unsigned_newline(t4);
  t5 := Int64($00000000000000FF);
  Print_unsigned_newline(t5);
  t6 := Int64($00000000000000FF);
  Print_signed_newline(t6);
  t7 := Int64($00000000000000FF);
  Print_signed_newline(t7);
  t8 := Int64($00000000FFFFFFFF);
  Print_unsigned_newline(t8);
  t9 := Int64($00000000FFFFFFFF);
  Print_signed_newline(t9);
  t10 := Int64($000000007FFFFFFF);
  Print_signed_newline(t10);
  t11 := Int64($FFFFFFFF80000000);
  Print_signed_newline(t11);
  t12 := Int64($00000000FFFFFFFF);
  t13 := Int64($FFFFFFFF80000000);
  t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
  g4 := t14;
  t15 := g4;
  Print_signed_newline(t15);
end.
