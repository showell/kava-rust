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
  t9: Int64;
  t10: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000007);
  t5 := Int64($FFFFFFFFFFFFFFF9);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000009);
  t8 := Int64($FFFFFFFFFFFFFFF7);
  Print_signed_newline(t8);
  t9 := Int64($4004000000000000);
  t10 := Negate_f64(t9);
  Print_f64_newline(t10);
end.
