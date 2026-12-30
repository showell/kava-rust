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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4000000000000000);
  g0 := t0;
  t1 := Int64($4000000000000000);
  t2 := Int64($0000000000000001);
  t3 := Multiply_i64(t1, t2, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t3);
  t4 := Int64($4000000000000000);
  t5 := Int64($0000000000000002);
  t6 := Multiply_i64(t4, t5, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t6);
end.
