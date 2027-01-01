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
  t0 := Int64($0000000000000001);
  Print_signed_newline(t0);
  t1 := Int64($C3E0000000000001);
  t2 := Truncate_to_i64(t1, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t2);
end.
