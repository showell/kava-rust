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
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4000000000000000);
  t1 := Sqrt_f64(t0);
  g0 := t1;
  t2 := Int64($3FE0000000000000);
  g1 := t2;
  t3 := g0;
  t4 := g0;
  t5 := Multiply_f64(t3, t4);
  t6 := Int64($4000000000000000);
  if not (Not_equal_f64(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 4, column 1): got ');
    Diagnostic_f64(t5);
    Diagnostic_text(', expected != ');
    Diagnostic_f64(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t7 := Int64($3FE0000000000000);
  t8 := Int64($3FE0000000000000);
  t9 := Add_f64(t7, t8);
  t10 := Int64($3FF0000000000000);
  if not (Equal_f64(t9, t10)) then begin
    Diagnostic_text('kava: expect failed (line 5, column 1): got ');
    Diagnostic_f64(t9);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t10);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t11 := g0;
  t12 := Int64($3FF0000000000000);
  if not (Greater_f64(t11, t12)) then begin
    Diagnostic_text('kava: expect failed (line 6, column 1): got ');
    Diagnostic_f64(t11);
    Diagnostic_text(', expected > ');
    Diagnostic_f64(t12);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t13 := g0;
  t14 := Int64($4000000000000000);
  if not (Less_f64(t13, t14)) then begin
    Diagnostic_text('kava: expect failed (line 7, column 1): got ');
    Diagnostic_f64(t13);
    Diagnostic_text(', expected < ');
    Diagnostic_f64(t14);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t15 := Int64($3FE0000000000000);
  t16 := Int64($3FE0000000000000);
  if not (Less_equal_f64(t15, t16)) then begin
    Diagnostic_text('kava: expect failed (line 8, column 1): got ');
    Diagnostic_f64(t15);
    Diagnostic_text(', expected <= ');
    Diagnostic_f64(t16);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t17 := Int64($3FE0000000000000);
  t18 := Int64($0000000000000000);
  if not (Greater_equal_f64(t17, t18)) then begin
    Diagnostic_text('kava: expect failed (line 9, column 1): got ');
    Diagnostic_f64(t17);
    Diagnostic_text(', expected >= ');
    Diagnostic_f64(t18);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t19 := g0;
  Print_f64_newline(t19);
end.
