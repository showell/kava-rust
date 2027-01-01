program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($8000000000000000);
  t1 := Int64($FFFFFFFFFFFFFFFF);
  t2 := Multiply_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t2);
end.
