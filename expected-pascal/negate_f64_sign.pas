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
  t8: Int64;
  t9: Int64;
  t10: Int64;
  t11: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000000);
  t3 := Divide_f64(t1, t2);
  g1 := t3;
  t4 := Int64($0000000000000000);
  t5 := Negate_f64(t4);
  Print_f64_newline(t5);
  t6 := Int64($0000000000000000);
  t7 := Negate_f64(t6);
  t8 := Negate_f64(t7);
  Print_f64_newline(t8);
  t9 := g1;
  t10 := Negate_f64(t9);
  Print_f64_newline(t10);
  t11 := Int64($8000000000000000);
  Print_f64_newline(t11);
end.
