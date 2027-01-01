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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, '#0f172a');
  Set_string_lit(1, '#38bdf8');
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($0000000000000003);
    if not (Less_signed(t2, t3)) then Break;
    t4 := Int64($4054000000000000);
    t5 := g1;
    t6 := To_f64_signed(t5);
    t7 := Int64($4044000000000000);
    t8 := Multiply_f64(t6, t7);
    t9 := Add_f64(t4, t8);
    g2 := t9;
    t10 := Int64($0000000000000000);
    Draw_background(t10);
    t11 := Int64($0000000000000001);
    Draw_fill(t11);
    t13 := Int64($4069000000000000);
    t14 := Int64($4038000000000000);
    Write('circle ');
    Print_f64(t9);
    Write(' ');
    Print_f64(t13);
    Write(' ');
    Print_f64_newline(t14);
    t15 := Int64($4049000000000000);
    Write('frame ');
    Print_f64_newline(t15);
    t16 := g0;
    t18 := Add_f64(t16, t9);
    g0 := t18;
    t19 := g1;
    t20 := Int64($0000000000000001);
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    g1 := t21;
  end;
  t22 := g0;
  t23 := Int64($4076800000000000);
  if not (Equal_f64(t22, t23)) then begin
    Diagnostic_text('kava: expect failed (line 21, column 1): got ');
    Diagnostic_f64(t22);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t23);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
