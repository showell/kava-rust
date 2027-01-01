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
  t13: Int64;
  t14: Int64;
  t15: Int64;
  t16: Int64;
  t17: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4008000000000000);
  t1 := Int64($4008000000000000);
  if not (Equal_f64(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 9, column 1): got ');
    Diagnostic_f64(t0);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := Int64($4010000000000000);
  t3 := Int64($4010000000000000);
  if not (Equal_f64(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 10, column 1): got ');
    Diagnostic_f64(t2);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($4014000000000000);
  t5 := Int64($4014000000000000);
  if not (Equal_f64(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 11, column 1): got ');
    Diagnostic_f64(t4);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := Int64($BFF0000000000000);
  t7 := Int64($BFF0000000000000);
  if not (Equal_f64(t6, t7)) then begin
    Diagnostic_text('kava: expect failed (line 12, column 1): got ');
    Diagnostic_f64(t6);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t7);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t8 := Int64($0000000000000000);
  t9 := Int64($0000000000000000);
  if not (Equal_f64(t8, t9)) then begin
    Diagnostic_text('kava: expect failed (line 17, column 1): got ');
    Diagnostic_f64(t8);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t9);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t10 := Int64($0000000000000000);
  t11 := Int64($0000000000000000);
  if not (Equal_f64(t10, t11)) then begin
    Diagnostic_text('kava: expect failed (line 18, column 1): got ');
    Diagnostic_f64(t10);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t11);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t12 := Int64($3FF0000000000000);
  t13 := Int64($3FF0000000000000);
  if not (Equal_f64(t12, t13)) then begin
    Diagnostic_text('kava: expect failed (line 19, column 1): got ');
    Diagnostic_f64(t12);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t13);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t14 := Int64($4018000000000000);
  t15 := Int64($4018000000000000);
  if not (Equal_f64(t14, t15)) then begin
    Diagnostic_text('kava: expect failed (line 22, column 1): got ');
    Diagnostic_f64(t14);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t15);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t16 := Int64($0000000000000005);
  Print_signed_newline(t16);
  t17 := Int64($0000000000000006);
  Print_signed_newline(t17);
end.
