program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  t0 := Int64($00000000000000FF);
  Print_unsigned_newline(t0);
  t1 := Int64($00000000000000FF);
  t2 := Int64($0000000000000001);
  t3 := Add_narrow(t1, t2, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t4 := Int64($00000000000000FF);
  t5 := Int64($0000000000000000);
  t6 := Divide_unsigned(t4, t5, 'kava: division by zero'#10, 1);
  g0 := t3;
  Print_unsigned_newline(t3);
end.
