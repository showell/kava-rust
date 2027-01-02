program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t1 := Int64($3FF0000000000000);
  t2 := Int64($4000000000000000);
  Make_array(0, 8, [t1], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [t2], 'kava: out of memory'#10, 1);
  Pop(Int64($0000000000000000), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000001), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000000), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000001), 8, 'kava: index out of bounds'#10, 1);
  t0 := Length(Int64($0000000000000000));
  Print_signed_newline(t0);
end.
