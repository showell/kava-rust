program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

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
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($7FF0000000000000);
  Print_f64_newline(t0);
  t1 := Int64($FFF0000000000000);
  Print_f64_newline(t1);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000000);
  t4 := Divide_f64(t2, t3);
  Print_f64_newline(t4);
  t5 := Int64($BFF0000000000000);
  t6 := Sqrt_f64(t5);
  Print_f64_newline(t6);
  t7 := Int64($8000000000000000);
  Print_f64_newline(t7);
  t8 := Int64($0000000000000000);
  Print_f64_newline(t8);
end.
