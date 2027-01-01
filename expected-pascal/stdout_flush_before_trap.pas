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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(1);
  Set_string_lit(0, 'before trap');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000000);
  t5 := Divide_signed(t3, t4, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Print_signed_newline(t5);
end.
