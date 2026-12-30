program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
  t16: Int64;
  t17: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($BFF0000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($BFF0000000000000);
  t3 := Multiply_f64(t1, t2);
  g1 := t3;
  t4 := Int64($0000000000000000);
  g2 := t4;
  t5 := Int64($0000000000000001);
  g3 := t5;
  t6 := Int64($0000000000000000);
  g4 := t6;
  t7 := g1;
  Print_f64_newline(t7);
  t8 := g1;
  t9 := Int64($0000000000000000);
  if Equal_f64(t8, t9) then begin
    t10 := Int64($0000000000000001);
    t12 := t10;
  end else begin
    t11 := Int64($0000000000000000);
    t12 := t11;
  end;
  Print_signed_newline(t12);
  t13 := g1;
  t14 := Int64($0000000000000000);
  if Less_f64(t13, t14) then begin
    t15 := Int64($0000000000000001);
    t17 := t15;
  end else begin
    t16 := Int64($0000000000000000);
    t17 := t16;
  end;
  Print_signed_newline(t17);
end.
