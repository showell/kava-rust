program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
  t20: Int64;
  t21: Int64;
  t22: Int64;
  t23: Int64;
  t24: Int64;
  t25: Int64;
  t26: Int64;
  t27: Int64;
  t28: Int64;
  t29: Int64;
  t30: Int64;
  t31: Int64;
  t32: Int64;
  t33: Int64;
  t34: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  g0 := t2;
  t4 := Int64($3FF0000000000000);
  if Less_f64(t2, t4) then begin
    t5 := Int64($0000000000000001);
    Print_signed_newline(t5);
  end else begin
    t6 := Int64($0000000000000000);
    Print_signed_newline(t6);
  end;
  while True do begin
    if not (Equal_f64(t2, t2)) then Break;
    t9 := Int64($0000000000000001);
    Print_signed_newline(t9);
  end;
  t11 := Int64($3FF0000000000000);
  if Greater_f64(t2, t11) then begin
    t12 := Int64($3FF0000000000000);
    t14 := t12;
  end else begin
    t13 := Int64($4000000000000000);
    t14 := t13;
  end;
  g1 := t14;
  Print_f64_newline(t14);
  t17 := Int64($3FF0000000000000);
  if Greater_equal_f64(t2, t17) then begin
    t18 := Int64($3FF0000000000000);
    t20 := t18;
  end else begin
    t19 := Int64($4000000000000000);
    t20 := t19;
  end;
  Print_f64_newline(t20);
  t22 := Int64($3FF0000000000000);
  if Less_equal_f64(t2, t22) then begin
    t23 := Int64($0000000000000001);
    t25 := t23;
  end else begin
    t24 := Int64($0000000000000000);
    t25 := t24;
  end;
  Print_signed_newline(t25);
  t27 := Int64($3FF0000000000000);
  if Less_equal_f64(t2, t27) then begin
    t28 := Int64($0000000000000001);
    t30 := t28;
  end else begin
    t29 := Int64($0000000000000000);
    t30 := t29;
  end;
  g2 := t30;
  Print_signed_newline(t30);
  if not (Not_equal_f64(t2, t2)) then begin
    Diagnostic_text('kava: expect failed (line 22, column 1): got ');
    Diagnostic_f64(t2);
    Diagnostic_text(', expected != ');
    Diagnostic_f64(t2);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t34 := Int64($4000000000000000);
  Print_f64_newline(t34);
end.
