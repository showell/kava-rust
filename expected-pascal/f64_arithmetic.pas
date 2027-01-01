program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FD3333333333334);
  Print_f64_newline(t0);
  t1 := Int64($3FB999999999999A);
  Print_f64_newline(t1);
  t2 := Int64($4010000000000000);
  Print_f64_newline(t2);
  t3 := Int64($4035000000000000);
  Print_f64_newline(t3);
  t4 := Int64($4002AAAAAAAAAAAB);
  Print_f64_newline(t4);
end.
