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
  t9: Int64;
  t10: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($406FE00000000000);
  Print_f64_newline(t0);
  t1 := Int64($0000000000000000);
  Print_f64_newline(t1);
  t2 := Int64($41EFFFFFFFE00000);
  Print_f64_newline(t2);
  t3 := Int64($0000000000000000);
  Print_f64_newline(t3);
  t4 := Int64($41DFFFFFFFC00000);
  Print_f64_newline(t4);
  t5 := Int64($C1E0000000000000);
  Print_f64_newline(t5);
  t6 := Int64($43F0000000000000);
  Print_f64_newline(t6);
  t7 := Int64($0000000000000000);
  Print_f64_newline(t7);
  t8 := Int64($43E0000000000000);
  Print_f64_newline(t8);
  t9 := Int64($C3E0000000000000);
  Print_f64_newline(t9);
  t10 := Int64($43E0000000000001);
  Print_f64_newline(t10);
end.
