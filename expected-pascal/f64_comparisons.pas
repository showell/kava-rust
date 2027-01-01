program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  t39: Int64;
  t40: Int64;
  t41: Int64;
  t42: Int64;
  t43: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  g0 := t2;
  t3 := Int64($0000000000000001);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000001);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000000);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000000);
  Print_signed_newline(t6);
  t7 := Int64($0000000000000000);
  Print_signed_newline(t7);
  t8 := Int64($0000000000000001);
  Print_signed_newline(t8);
  t9 := Int64($0000000000000001);
  Print_signed_newline(t9);
  t10 := Int64($0000000000000001);
  Print_signed_newline(t10);
  t11 := Int64($0000000000000001);
  Print_signed_newline(t11);
  t13 := Int64($3FF0000000000000);
  if Less_f64(t2, t13) then begin
    t14 := Int64($0000000000000001);
    t16 := t14;
  end else begin
    t15 := Int64($0000000000000000);
    t16 := t15;
  end;
  Print_signed_newline(t16);
  t18 := Int64($3FF0000000000000);
  if Less_equal_f64(t2, t18) then begin
    t19 := Int64($0000000000000001);
    t21 := t19;
  end else begin
    t20 := Int64($0000000000000000);
    t21 := t20;
  end;
  Print_signed_newline(t21);
  t23 := Int64($3FF0000000000000);
  if Greater_f64(t2, t23) then begin
    t24 := Int64($0000000000000001);
    t26 := t24;
  end else begin
    t25 := Int64($0000000000000000);
    t26 := t25;
  end;
  Print_signed_newline(t26);
  t28 := Int64($3FF0000000000000);
  if Greater_equal_f64(t2, t28) then begin
    t29 := Int64($0000000000000001);
    t31 := t29;
  end else begin
    t30 := Int64($0000000000000000);
    t31 := t30;
  end;
  Print_signed_newline(t31);
  if Equal_f64(t2, t2) then begin
    t34 := Int64($0000000000000001);
    t36 := t34;
  end else begin
    t35 := Int64($0000000000000000);
    t36 := t35;
  end;
  Print_signed_newline(t36);
  if Not_equal_f64(t2, t2) then begin
    t39 := Int64($0000000000000001);
    t41 := t39;
  end else begin
    t40 := Int64($0000000000000000);
    t41 := t40;
  end;
  Print_signed_newline(t41);
  t42 := Int64($3FF0000000000000);
  Print_f64_newline(t42);
  t43 := Int64($4000000000000000);
  Print_f64_newline(t43);
end.
