program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [], 'kava: out of memory'#10, 1);
  Pop(Int64($0000000000000000), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000001), 8, 'kava: index out of bounds'#10, 1);
end.
