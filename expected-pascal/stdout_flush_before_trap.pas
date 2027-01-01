program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(1);
  Set_string_lit(0, 'before trap');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000000);
  t3 := Divide_signed(t1, t2, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Print_signed_newline(t3);
end.
