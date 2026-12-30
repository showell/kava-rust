program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000007);
  g0 := t0;
  t1 := Int64($0000000000000003);
  g1 := t1;
  t2 := Int64($0000000000000007);
  t3 := Int64($0000000000000007);
  t4 := Int64($0000000000000003);
  if Less_signed(t3, t4) then begin
    t5 := Int64($0000000000000007);
    t7 := t5;
  end else begin
    t6 := Int64($0000000000000003);
    t7 := t6;
  end;
  t8 := Add_i64(t2, t7, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t8);
  t9 := Int64($0000000000000007);
  t10 := Int64($0000000000000003);
  if Less_signed(t9, t10) then begin
    t11 := Int64($0000000000000007);
    t13 := t11;
  end else begin
    t12 := Int64($0000000000000003);
    t13 := t12;
  end;
  t14 := Int64($0000000000000002);
  if Less_signed(t9, t10) then begin
    t25 := Int64($000000000000000E);
    t15 := t25;
  end else begin
    t26 := Int64($0000000000000006);
    t15 := t26;
  end;
  Print_signed_newline(t15);
  t16 := Int64($3FE0000000000000);
  g2 := t16;
  t17 := Int64($4000000000000000);
  g3 := t17;
  t18 := g2;
  t19 := g2;
  t20 := g3;
  if Greater_f64(t19, t20) then begin
    t21 := g2;
    t23 := t21;
  end else begin
    t22 := g3;
    t23 := t22;
  end;
  t24 := Multiply_f64(t18, t23);
  Print_f64_newline(t24);
end.
