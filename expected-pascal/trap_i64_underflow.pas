program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($7FFFFFFFFFFFFFFF);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($7FFFFFFFFFFFFFFF);
  t3 := Int64($8000000000000001);
  t4 := Int64($0000000000000001);
  t5 := Int64($8000000000000000);
  g1 := t5;
  Print_signed_newline(t5);
  t8 := Int64($0000000000000001);
  t9 := Subtract_i64(t5, t8, 'kava: i64 overflow'#10, 1);
  g2 := t9;
  Print_signed_newline(t9);
end.
