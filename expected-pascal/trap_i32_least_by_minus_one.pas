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
  t0 := Int64($0000000000000000);
  Print_signed_newline(t0);
  t1 := Int64($FFFFFFFF80000000);
  t2 := Int64($FFFFFFFFFFFFFFFF);
  t3 := Divide_signed(t1, t2, Int64($FFFFFFFF80000000), 'kava: i32 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Print_signed_newline(t3);
end.
