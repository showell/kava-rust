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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'hero');
  Set_string_lit(1, 'mini');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($3FEB7D41743E963E);
  Print_f64_newline(t1);
  t2 := Int64($0000000000000001);
  Print_string_newline(t2);
  t3 := Int64($3FE49DF1172EF0AE);
  Print_f64_newline(t3);
  t4 := Int64($3FF5555555555556);
  Print_f64_newline(t4);
  t5 := Int64($4014000000000000);
  Print_f64_newline(t5);
  t6 := Int64($000000000000000C);
  Print_signed_newline(t6);
end.
