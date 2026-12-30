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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  g0 := t1;
  t2 := g0;
  t3 := Int64($0000000000000001);
  t4 := Subtract_i64(t2, t3, 'kava: i64 overflow'#10, 1);
  t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t5);
end.
