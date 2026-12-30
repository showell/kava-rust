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
  t12: Int64;
  t13: Int64;
  t14: Int64;
  t15: Int64;
  t16: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($BFF0000000000000);
  g1 := t1;
  t2 := Int64($3FF0000000000000);
  t3 := Int64($0000000000000000);
  t4 := Divide_f64(t2, t3);
  Print_f64_newline(t4);
  t5 := Int64($BFF0000000000000);
  t6 := Int64($0000000000000000);
  t7 := Divide_f64(t5, t6);
  Print_f64_newline(t7);
  t8 := Int64($0000000000000000);
  t9 := Int64($0000000000000000);
  t10 := Divide_f64(t8, t9);
  Print_f64_newline(t10);
  t11 := Int64($BFF0000000000000);
  t12 := Sqrt_f64(t11);
  Print_f64_newline(t12);
  t13 := Int64($0000000000000000);
  t14 := Int64($BFF0000000000000);
  t15 := Multiply_f64(t13, t14);
  Print_f64_newline(t15);
  t16 := Int64($0000000000000000);
  Print_f64_newline(t16);
end.
