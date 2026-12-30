program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
  t0 := Int64($00000000000000C8);
  g0 := t0;
  t1 := Int64($0000000000000038);
  g1 := t1;
  t2 := Int64($00000000000000C8);
  Print_unsigned_newline(t2);
  t3 := Int64($00000000000000C8);
  t4 := Int64($0000000000000038);
  t5 := Add_narrow(t3, t4, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  Print_unsigned_newline(t5);
end.
