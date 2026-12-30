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
  t0 := Int64($FFFFFFFFFFFFFFFF);
  g0 := t0;
  t1 := Int64($FFFFFFFFFFFFFFFF);
  Print_unsigned_newline(t1);
  t2 := Int64($FFFFFFFFFFFFFFFF);
  t3 := Int64($0000000000000001);
  t4 := Add_u64(t2, t3, 'kava: u64 overflow'#10, 1);
  g1 := t4;
  t5 := g1;
  Print_unsigned_newline(t5);
end.
