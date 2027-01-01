program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
  t11: Int64;
  t12: Int64;
  t13: Int64;
  t14: Int64;
  t15: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  g0 := t2;
  t3 := Int64($400A000000000000);
  Print_f64_newline(t3);
  t4 := Int64($3FF8000000000000);
  Print_f64_newline(t4);
  t5 := Int64($0000000000000000);
  Print_f64_newline(t5);
  t6 := Int64($0000000000000000);
  Print_f64_newline(t6);
  t7 := Int64($7FF0000000000000);
  Print_f64_newline(t7);
  g1 := t2;
  t11 := Int64($0000000000000000);
  if Less_equal_f64(t2, t11) then begin
    t12 := Int64($0000000000000000);
    t14 := Subtract_f64(t12, t2);
    t9 := t14;
  end else begin
    t9 := t2;
  end;
  Print_f64_newline(t9);
end.
