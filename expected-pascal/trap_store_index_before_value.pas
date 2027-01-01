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
  t7: Int64;
  t8: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t3 := Int64($4563918244F40000);
  t4 := Int64($4563918244F40000);
  t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
  t6 := Int64($4563918244F40000);
  t7 := Int64($0000000000000000);
  t8 := Divide_signed(t6, t7, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Assign_index(Int64($0000000000000000), t5, t8, 'kava: index out of bounds'#10, 1);
end.
