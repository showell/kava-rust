program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(Int64($0000000000000000), t0, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t1);
end.
