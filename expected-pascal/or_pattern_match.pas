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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(4);
  Set_string_lit(0, 'still');
  Set_string_lit(1, 'moving');
  Set_string_lit(2, 'fast');
  Set_string_lit(3, 'brisk');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($0000000000000001);
  Print_string_newline(t1);
  t2 := Int64($0000000000000001);
  Print_string_newline(t2);
  t3 := Int64($0000000000000002);
  Print_string_newline(t3);
  t4 := Int64($0000000000000000);
  Print_string_newline(t4);
  t5 := Int64($0000000000000000);
  Print_signed_newline(t5);
  t6 := Int64($000000000000000A);
  Print_signed_newline(t6);
  t7 := Int64($000000000000000A);
  Print_signed_newline(t7);
end.
