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
  t0 := Int64($0000000000000003);
  t1 := Int64($0000000000000007);
  if not (Less_signed(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 4, column 1): got ');
    Diagnostic_signed(t0);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := Int64($0000000000000003);
  t3 := Int64($0000000000000003);
  if not (Less_equal_signed(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 5, column 1): got ');
    Diagnostic_signed(t2);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($0000000000000007);
  t5 := Int64($0000000000000003);
  if not (Greater_signed(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 6, column 1): got ');
    Diagnostic_signed(t4);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := Int64($0000000000000007);
  t7 := Int64($0000000000000007);
  if not (Greater_equal_signed(t6, t7)) then begin
    Diagnostic_text('kava: expect failed (line 7, column 1): got ');
    Diagnostic_signed(t6);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t7);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t8 := Int64($0000000000000003);
  t9 := Int64($0000000000000003);
  if not (Equal_integer(t8, t9)) then begin
    Diagnostic_text('kava: expect failed (line 8, column 1): got ');
    Diagnostic_signed(t8);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t9);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t10 := Int64($0000000000000003);
  t11 := Int64($0000000000000007);
  if not (Not_equal_integer(t10, t11)) then begin
    Diagnostic_text('kava: expect failed (line 9, column 1): got ');
    Diagnostic_signed(t10);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t11);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t12 := Int64($FFFFFFFFFFFFFFFD);
  t13 := Int64($0000000000000003);
  if not (Less_signed(t12, t13)) then begin
    Diagnostic_text('kava: expect failed (line 12, column 1): got ');
    Diagnostic_signed(t12);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t13);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t14 := Int64($FFFFFFFFFFFFFFFD);
  t15 := Int64($0000000000000000);
  if not (Less_equal_signed(t14, t15)) then begin
    Diagnostic_text('kava: expect failed (line 13, column 1): got ');
    Diagnostic_signed(t14);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t15);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t16 := Int64($0000000000000003);
  t17 := Int64($FFFFFFFFFFFFFFFD);
  if not (Greater_signed(t16, t17)) then begin
    Diagnostic_text('kava: expect failed (line 14, column 1): got ');
    Diagnostic_signed(t16);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t17);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t18 := Int64($FFFFFFFFFFFFFFFD);
  t19 := Int64($FFFFFFFFFFFFFFFD);
  if not (Greater_equal_signed(t18, t19)) then begin
    Diagnostic_text('kava: expect failed (line 15, column 1): got ');
    Diagnostic_signed(t18);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t19);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t20 := Int64($FFFFFFFFFFFFFFFD);
  t21 := Int64($0000000000000003);
  if not (Not_equal_integer(t20, t21)) then begin
    Diagnostic_text('kava: expect failed (line 16, column 1): got ');
    Diagnostic_signed(t20);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t21);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t22 := Int64($0000000000000001);
  t23 := Int64($FFFFFFFFFFFFFFFF);
  if not (Less_unsigned(t22, t23)) then begin
    Diagnostic_text('kava: expect failed (line 19, column 1): got ');
    Diagnostic_unsigned(t22);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t23);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t24 := Int64($0000000000000001);
  t25 := Int64($0000000000000001);
  if not (Less_equal_unsigned(t24, t25)) then begin
    Diagnostic_text('kava: expect failed (line 20, column 1): got ');
    Diagnostic_unsigned(t24);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t25);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := Int64($FFFFFFFFFFFFFFFF);
  t27 := Int64($0000000000000001);
  if not (Greater_unsigned(t26, t27)) then begin
    Diagnostic_text('kava: expect failed (line 21, column 1): got ');
    Diagnostic_unsigned(t26);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t27);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t28 := Int64($FFFFFFFFFFFFFFFF);
  t29 := Int64($FFFFFFFFFFFFFFFF);
  if not (Greater_equal_unsigned(t28, t29)) then begin
    Diagnostic_text('kava: expect failed (line 22, column 1): got ');
    Diagnostic_unsigned(t28);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t29);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t30 := Int64($0000000000000001);
  t31 := Int64($FFFFFFFFFFFFFFFF);
  if not (Less_equal_unsigned(t30, t31)) then begin
    Diagnostic_text('kava: expect failed (line 23, column 1): got ');
    Diagnostic_unsigned(t30);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t31);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t32 := Int64($FFFFFFFFFFFFFFFF);
  t33 := Int64($0000000000000001);
  if not (Greater_equal_unsigned(t32, t33)) then begin
    Diagnostic_text('kava: expect failed (line 24, column 1): got ');
    Diagnostic_unsigned(t32);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t33);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t34 := Int64($FFFFFFFFFFFFFFFF);
  t35 := Int64($FFFFFFFFFFFFFFFF);
  if not (Equal_integer(t34, t35)) then begin
    Diagnostic_text('kava: expect failed (line 25, column 1): got ');
    Diagnostic_unsigned(t34);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t35);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t36 := Int64($FFFFFFFFFFFFFFFF);
  t37 := Int64($0000000000000001);
  if not (Not_equal_integer(t36, t37)) then begin
    Diagnostic_text('kava: expect failed (line 26, column 1): got ');
    Diagnostic_unsigned(t36);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t37);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
