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
  t6: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000004B);
  Write_u8(t0);
  t1 := Int64($0000000000000033);
  Write_u8(t1);
  t2 := Int64($0000000000000044);
  Write_u8(t2);
  t3 := Int64($0000000000000031);
  Write_u8(t3);
  t4 := Int64($000000003144334B);
  Write_u32(t4);
  t5 := Int64($4028486880000000);
  Write_f32(t5);
  t6 := Int64($000000000000000A);
  Write_u8(t6);
  Write_flush;
end.
