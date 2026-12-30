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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FF0000000000000);
  g0 := t0;
  t1 := Int64($43E0000000000000);
  g1 := t1;
  t2 := Int64($3FF0000000000000);
  t3 := Truncate_to_i64(t2, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t3);
  t4 := Int64($43E0000000000000);
  t5 := Truncate_to_i64(t4, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t5);
end.
