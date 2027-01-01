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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t3 := Int64($3FE0000000000000);
  Print_f64_newline(t3);
  t4 := Int64($FFFFFFFFFFFFFFFE);
  Print_signed_newline(t4);
  t5 := Int64($BFE0000000000000);
  Print_f64_newline(t5);
end.
