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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FF0000000000000);
  t1 := Int64($4000000000000000);
  t2 := Int64($4008000000000000);
  t3 := Int64($4010000000000000);
  Make_array(0, 8, [t0, t2], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [t1, t3], 'kava: out of memory'#10, 1);
  t4 := Int64($0000000000000002);
  g0 := t4;
  t6 := Index(Int64($0000000000000001), t4, 'kava: index out of bounds'#10, 1);
  Print_f64_newline(t6);
end.
