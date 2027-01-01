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
  Print_unsigned_newline(t0);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000001);
  t1 := Subtract_narrow(t2, t3, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  Print_unsigned_newline(t1);
end.
