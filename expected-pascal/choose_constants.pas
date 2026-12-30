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
  g7: Int64;
  g8: Int64;
  g9: Int64;
procedure f0(l0: Int64; l1: Int64); forward;
procedure f1(l0: Int64; l1: Int64); forward;

procedure f0(l0: Int64; l1: Int64);
var
  l2: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l2 := t0;
  t1 := l0;
  t2 := l1;
  if Less_signed(t1, t2) then begin
    t3 := Int64($0000000000000007);
    t5 := t3;
  end else begin
    t4 := Int64($7FFFFFFFFFFFFFFF);
    t5 := t4;
  end;
  l2 := t5;
  t6 := l2;
  Print_signed_newline(t6);
  t7 := l0;
  t8 := l1;
  if Less_equal_signed(t7, t8) then begin
    t9 := Int64($0000000000000007);
    t11 := t9;
  end else begin
    t10 := Int64($7FFFFFFFFFFFFFFF);
    t11 := t10;
  end;
  l2 := t11;
  t12 := l2;
  Print_signed_newline(t12);
  t13 := l0;
  t14 := l1;
  if Greater_signed(t13, t14) then begin
    t15 := Int64($0000000000000007);
    t17 := t15;
  end else begin
    t16 := Int64($7FFFFFFFFFFFFFFF);
    t17 := t16;
  end;
  l2 := t17;
  t18 := l2;
  Print_signed_newline(t18);
  t19 := l0;
  t20 := l1;
  if Greater_equal_signed(t19, t20) then begin
    t21 := Int64($0000000000000007);
    t23 := t21;
  end else begin
    t22 := Int64($7FFFFFFFFFFFFFFF);
    t23 := t22;
  end;
  l2 := t23;
  t24 := l2;
  Print_signed_newline(t24);
  t25 := l0;
  t26 := l1;
  if Equal_integer(t25, t26) then begin
    t27 := Int64($0000000000000007);
    t29 := t27;
  end else begin
    t28 := Int64($7FFFFFFFFFFFFFFF);
    t29 := t28;
  end;
  l2 := t29;
  t30 := l2;
  Print_signed_newline(t30);
  t31 := l0;
  t32 := l1;
  if Not_equal_integer(t31, t32) then begin
    t33 := Int64($0000000000000007);
    t35 := t33;
  end else begin
    t34 := Int64($7FFFFFFFFFFFFFFF);
    t35 := t34;
  end;
  l2 := t35;
  t36 := l2;
  Print_signed_newline(t36);
  Leave_call;
end;

procedure f1(l0: Int64; l1: Int64);
var
  l2: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l2 := t0;
  t1 := l0;
  t2 := l1;
  if Less_unsigned(t1, t2) then begin
    t3 := Int64($FFFFFFFFFFFFFFFF);
    t5 := t3;
  end else begin
    t4 := Int64($0000000000000000);
    t5 := t4;
  end;
  l2 := t5;
  t6 := l2;
  Print_unsigned_newline(t6);
  t7 := l0;
  t8 := l1;
  if Less_equal_unsigned(t7, t8) then begin
    t9 := Int64($FFFFFFFFFFFFFFFF);
    t11 := t9;
  end else begin
    t10 := Int64($0000000000000000);
    t11 := t10;
  end;
  l2 := t11;
  t12 := l2;
  Print_unsigned_newline(t12);
  t13 := l0;
  t14 := l1;
  if Greater_unsigned(t13, t14) then begin
    t15 := Int64($FFFFFFFFFFFFFFFF);
    t17 := t15;
  end else begin
    t16 := Int64($0000000000000000);
    t17 := t16;
  end;
  l2 := t17;
  t18 := l2;
  Print_unsigned_newline(t18);
  t19 := l0;
  t20 := l1;
  if Greater_equal_unsigned(t19, t20) then begin
    t21 := Int64($FFFFFFFFFFFFFFFF);
    t23 := t21;
  end else begin
    t22 := Int64($0000000000000000);
    t23 := t22;
  end;
  l2 := t23;
  t24 := l2;
  Print_unsigned_newline(t24);
  t25 := l0;
  t26 := l1;
  if Equal_integer(t25, t26) then begin
    t27 := Int64($FFFFFFFFFFFFFFFF);
    t29 := t27;
  end else begin
    t28 := Int64($0000000000000000);
    t29 := t28;
  end;
  l2 := t29;
  t30 := l2;
  Print_unsigned_newline(t30);
  t31 := l0;
  t32 := l1;
  if Not_equal_integer(t31, t32) then begin
    t33 := Int64($FFFFFFFFFFFFFFFF);
    t35 := t33;
  end else begin
    t34 := Int64($0000000000000000);
    t35 := t34;
  end;
  l2 := t35;
  t36 := l2;
  Print_unsigned_newline(t36);
  Leave_call;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t1 := Int64($0000000000000002);
  g1 := t1;
  t2 := Int64($0000000000000003);
  g2 := t2;
  t3 := Int64($0000000000000000);
  g3 := t3;
  t4 := Int64($0000000000000005);
  g4 := t4;
  t5 := Int64($0000000000000000);
  t6 := Int64($0000000000000005);
  t7 := Subtract_i64(t5, t6, 'kava: i64 overflow'#10, 1);
  g5 := t7;
  t8 := Int64($0000000000000001);
  g6 := t8;
  t9 := Int64($0000000000000002);
  g7 := t9;
  t10 := Int64($0000000000000003);
  g8 := t10;
  t11 := Int64($FFFFFFFFFFFFFFFF);
  g9 := t11;
  t12 := Int64($0000000000000001);
  t13 := Int64($0000000000000002);
  f0(t12, t13);
  t14 := Int64($0000000000000002);
  t15 := Int64($0000000000000002);
  f0(t14, t15);
  t16 := Int64($0000000000000003);
  t17 := Int64($0000000000000002);
  f0(t16, t17);
  t18 := g5;
  t19 := Int64($0000000000000002);
  f0(t18, t19);
  t20 := Int64($0000000000000001);
  t21 := Int64($0000000000000002);
  f1(t20, t21);
  t22 := Int64($0000000000000002);
  t23 := Int64($0000000000000002);
  f1(t22, t23);
  t24 := Int64($0000000000000003);
  t25 := Int64($0000000000000002);
  f1(t24, t25);
  t26 := Int64($FFFFFFFFFFFFFFFF);
  t27 := Int64($0000000000000002);
  f1(t26, t27);
end.
