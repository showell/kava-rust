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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t4 := Int64($8000000000000000);
  Print_signed_newline(t4);
  t5 := Int64($FFFFFFFF80000000);
  Print_signed_newline(t5);
  t6 := Int64($BFC5555555555549);
  Print_f64_newline(t6);
  t7 := Int64($0000000000000005);
  t8 := Int64($FFFFFFFFFFFFFFFE);
  t9 := Int64($FFFFFFFFFFFFFFF6);
  Print_signed_newline(t9);
end.
