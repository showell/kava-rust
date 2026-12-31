program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4024000000000000);
  t1 := Int64($4034000000000000);
  t2 := Int64($403E000000000000);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($4024000000000000);
  t4 := Int64($4034000000000000);
  Make_array(1, 8, [t3, t4], 'kava: out of memory'#10, 1);
  Draw_polygon(Int64($0000000000000000), Int64($0000000000000001), 'kava: index out of bounds'#10, 1);
end.
