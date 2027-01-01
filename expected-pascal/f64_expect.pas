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
  t11: Int64;
  t12: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4000000000000001);
  t1 := Int64($4000000000000000);
  if not (Not_equal_f64(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 4, column 1): got ');
    Diagnostic_f64(t0);
    Diagnostic_text(', expected != ');
    Diagnostic_f64(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := Int64($3FF0000000000000);
  t3 := Int64($3FF0000000000000);
  if not (Equal_f64(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 5, column 1): got ');
    Diagnostic_f64(t2);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($3FF6A09E667F3BCD);
  t5 := Int64($3FF0000000000000);
  if not (Greater_f64(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 6, column 1): got ');
    Diagnostic_f64(t4);
    Diagnostic_text(', expected > ');
    Diagnostic_f64(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := Int64($3FF6A09E667F3BCD);
  t7 := Int64($4000000000000000);
  if not (Less_f64(t6, t7)) then begin
    Diagnostic_text('kava: expect failed (line 7, column 1): got ');
    Diagnostic_f64(t6);
    Diagnostic_text(', expected < ');
    Diagnostic_f64(t7);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t8 := Int64($3FE0000000000000);
  t9 := Int64($3FE0000000000000);
  if not (Less_equal_f64(t8, t9)) then begin
    Diagnostic_text('kava: expect failed (line 8, column 1): got ');
    Diagnostic_f64(t8);
    Diagnostic_text(', expected <= ');
    Diagnostic_f64(t9);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t10 := Int64($3FE0000000000000);
  t11 := Int64($0000000000000000);
  if not (Greater_equal_f64(t10, t11)) then begin
    Diagnostic_text('kava: expect failed (line 9, column 1): got ');
    Diagnostic_f64(t10);
    Diagnostic_text(', expected >= ');
    Diagnostic_f64(t11);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t12 := Int64($3FF6A09E667F3BCD);
  Print_f64_newline(t12);
end.
