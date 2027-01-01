program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($4000000000000000);
  t2 := Multiply_f64(t0, t1);
  t3 := Int64($3FE0000000000000);
  t4 := Add_f64(t2, t3);
  Leave_call;
  Result := t4;
  Exit;
end;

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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t12 := Int64($3FF0000000000000);
  t13 := Int64($4000000000000000);
  t14 := Int64($4008000000000000);
  t15 := Int64($4010000000000000);
  t16 := Int64($4014000000000000);
  t17 := Int64($4018000000000000);
  t18 := Int64($401C000000000000);
  t19 := Int64($4020000000000000);
  t20 := Subtract_f64(t18, t19);
  t21 := Subtract_f64(t17, t20);
  t22 := Subtract_f64(t16, t21);
  t23 := Subtract_f64(t15, t22);
  t24 := Subtract_f64(t14, t23);
  t25 := Subtract_f64(t13, t24);
  t26 := Subtract_f64(t12, t25);
  Print_f64_newline(t26);
  t27 := Int64($3FF4000000000000);
  t28 := Int64($4008000000000000);
  t29 := Multiply_f64(t27, t28);
  t30 := Int64($3FF4000000000000);
  t31 := f0(t30);
  t32 := Int64($3FF4000000000000);
  t33 := Int64($3FD0000000000000);
  t34 := f0(t33);
  t35 := Subtract_f64(t32, t34);
  t36 := Divide_f64(t31, t35);
  t37 := Subtract_f64(t29, t36);
  Print_f64_newline(t37);
end.
