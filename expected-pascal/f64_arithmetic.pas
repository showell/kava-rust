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
  t16: Int64;
  t17: Int64;
  t18: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FB999999999999A);
  g0 := t0;
  t1 := Int64($3FC999999999999A);
  g1 := t1;
  t2 := Int64($401C000000000000);
  g2 := t2;
  t3 := Int64($4008000000000000);
  g3 := t3;
  t4 := Int64($3FB999999999999A);
  t5 := Int64($3FC999999999999A);
  t6 := Add_f64(t4, t5);
  Print_f64_newline(t6);
  t7 := Int64($3FC999999999999A);
  t8 := Int64($3FB999999999999A);
  t9 := Subtract_f64(t7, t8);
  Print_f64_newline(t9);
  t10 := Int64($401C000000000000);
  t11 := Int64($4008000000000000);
  t12 := Subtract_f64(t10, t11);
  Print_f64_newline(t12);
  t13 := Int64($401C000000000000);
  t14 := Int64($4008000000000000);
  t15 := Multiply_f64(t13, t14);
  Print_f64_newline(t15);
  t16 := Int64($401C000000000000);
  t17 := Int64($4008000000000000);
  t18 := Divide_f64(t16, t17);
  Print_f64_newline(t18);
end.
