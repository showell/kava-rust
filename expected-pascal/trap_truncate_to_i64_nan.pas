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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FF0000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000000);
  t3 := Divide_f64(t1, t2);
  g1 := t3;
  t4 := Int64($3FF0000000000000);
  t5 := Truncate_to_i64(t4, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t5);
  t6 := g1;
  t7 := Truncate_to_i64(t6, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t7);
end.
