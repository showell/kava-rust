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
  t0 := Int64($3FF0000800000000);
  Print_f64_newline(t0);
  t1 := Int64($7E37E43C8800759C);
  Print_f64_newline(t1);
  t2 := Int64($0000000000000001);
  Print_f64_newline(t2);
  t3 := Int64($3D06849B86A12B9B);
  Print_f64_newline(t3);
  t4 := Int64($3FF0000000000009);
  Print_f64_newline(t4);
  t5 := Int64($7FEFFFFFFFFFFFFF);
  Print_f64_newline(t5);
  t6 := Int64($0010000000000000);
  Print_f64_newline(t6);
end.
