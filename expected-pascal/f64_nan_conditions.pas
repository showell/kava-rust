program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
  g5: Int64;
  g6: Int64;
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
  t35: Int64;
  t36: Int64;
  t37: Int64;
  t38: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  g0 := t2;
  t3 := Int64($3FF0000000000000);
  g1 := t3;
  t4 := Int64($4000000000000000);
  g2 := t4;
  t5 := Int64($0000000000000001);
  g3 := t5;
  t6 := Int64($0000000000000000);
  g4 := t6;
  t7 := g0;
  t8 := Int64($3FF0000000000000);
  if Less_f64(t7, t8) then begin
    t9 := Int64($0000000000000001);
    Print_signed_newline(t9);
  end else begin
    t10 := Int64($0000000000000000);
    Print_signed_newline(t10);
  end;
  while True do begin
    t11 := g0;
    t12 := g0;
    if not (Equal_f64(t11, t12)) then Break;
    t13 := Int64($0000000000000001);
    Print_signed_newline(t13);
  end;
  t14 := g0;
  t15 := Int64($3FF0000000000000);
  if Greater_f64(t14, t15) then begin
    t16 := Int64($3FF0000000000000);
    t18 := t16;
  end else begin
    t17 := Int64($4000000000000000);
    t18 := t17;
  end;
  g5 := t18;
  t19 := g5;
  Print_f64_newline(t19);
  t20 := g0;
  t21 := Int64($3FF0000000000000);
  if Greater_equal_f64(t20, t21) then begin
    t22 := Int64($3FF0000000000000);
    t24 := t22;
  end else begin
    t23 := Int64($4000000000000000);
    t24 := t23;
  end;
  Print_f64_newline(t24);
  t25 := g0;
  t26 := Int64($3FF0000000000000);
  if Less_equal_f64(t25, t26) then begin
    t27 := Int64($0000000000000001);
    t29 := t27;
  end else begin
    t28 := Int64($0000000000000000);
    t29 := t28;
  end;
  Print_signed_newline(t29);
  t30 := g0;
  t31 := Int64($3FF0000000000000);
  if Less_equal_f64(t30, t31) then begin
    t32 := Int64($0000000000000001);
    t34 := t32;
  end else begin
    t33 := Int64($0000000000000000);
    t34 := t33;
  end;
  g6 := t34;
  t35 := g6;
  Print_signed_newline(t35);
  t36 := g0;
  t37 := g0;
  if not (Not_equal_f64(t36, t37)) then begin
    Diagnostic_text('kava: expect failed (line 22, column 1): got ');
    Diagnostic_f64(t36);
    Diagnostic_text(', expected != ');
    Diagnostic_f64(t37);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t38 := Int64($4000000000000000);
  Print_f64_newline(t38);
end.
