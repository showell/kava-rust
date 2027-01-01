program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  g0 := t2;
  t3 := Int64($8000000000000000);
  Print_f64_newline(t3);
  t4 := Int64($0000000000000000);
  Print_f64_newline(t4);
  t6 := Negate_f64(t2);
  Print_f64_newline(t6);
  t7 := Int64($8000000000000000);
  Print_f64_newline(t7);
end.
