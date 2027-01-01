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
  t0 := Int64($00000000FFFFFFFF);
  Print_unsigned_newline(t0);
  t1 := Int64($0000000000000000);
  Print_unsigned_newline(t1);
  t2 := Int64($00000000FFFFFFFF);
  Print_unsigned_newline(t2);
  t3 := Int64($00000000FFFFFFFF);
  Print_unsigned_newline(t3);
  t4 := Int64($0000000000000000);
  Print_unsigned_newline(t4);
  t5 := Int64($00000000FFFFFFFF);
  Print_unsigned_newline(t5);
  t6 := Int64($0000000000000000);
  Print_unsigned_newline(t6);
end.
