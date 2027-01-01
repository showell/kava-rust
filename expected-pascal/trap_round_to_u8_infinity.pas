program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($7FF0000000000000);
  t1 := Round_to_u8(t0, 'kava: no u8 for nan, an infinity or a value past u8'#10, 1);
  Print_unsigned_newline(t1);
end.
