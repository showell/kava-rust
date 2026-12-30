program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
procedure f0(a0: Int64; a1: Int64); forward;
procedure f1(a0: Int64; a1: Int64; l0: Int64); forward;
procedure f2(l0: Int64); forward;
procedure f3(a0: Int64); forward;

procedure f0(a0: Int64; a1: Int64);
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
  l6: Int64;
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
  t44: Int64;
  t45: Int64;
  t46: Int64;
  t47: Int64;
  t48: Int64;
  t49: Int64;
  t50: Int64;
  t51: Int64;
  t52: Int64;
  t53: Int64;
  t54: Int64;
  t55: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  t2 := Length(a0);
  l2 := t2;
  while True do begin
    t3 := l1;
    t4 := l2;
    if not (Less_signed(t3, t4)) then Break;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    t7 := l1;
    t8 := Index(a1, t7, 'kava: index out of bounds'#10, 1);
    t9 := Add_narrow(t6, t8, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    t10 := l0;
    t11 := Add_narrow(t9, t10, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    l3 := t11;
    t12 := l3;
    t13 := Int64($0000000000989680);
    if Greater_equal_unsigned(t12, t13) then begin
      t14 := Int64($0000000000000001);
      t16 := t14;
    end else begin
      t15 := Int64($0000000000000000);
      t16 := t15;
    end;
    l0 := t16;
    t17 := l1;
    t18 := l3;
    t19 := l0;
    t20 := Int64($0000000000989680);
    if Greater_equal_unsigned(t12, t13) then begin
      t50 := Int64($0000000000989680);
      t21 := t50;
    end else begin
      t51 := Int64($0000000000000000);
      t21 := t51;
    end;
    if Greater_equal_unsigned(t12, t13) then begin
      t52 := Subtract_narrow(t18, t13, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t22 := t52;
    end else begin
      t22 := t18;
    end;
    Assign_index(a0, t17, t22, 'kava: index out of bounds'#10, 1);
    t23 := l1;
    t24 := Int64($0000000000000001);
    t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
    l1 := t25;
  end;
  t26 := Length(a0);
  l4 := t26;
  t27 := Length(a1);
  l5 := t27;
  while True do begin
    t28 := l4;
    t29 := l5;
    if not (Less_signed(t28, t29)) then Break;
    t30 := l4;
    t31 := Index(a1, t30, 'kava: index out of bounds'#10, 1);
    t32 := l0;
    t33 := Add_narrow(t31, t32, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    l6 := t33;
    t34 := l6;
    t35 := Int64($0000000000989680);
    if Greater_equal_unsigned(t34, t35) then begin
      t36 := Int64($0000000000000001);
      t38 := t36;
    end else begin
      t37 := Int64($0000000000000000);
      t38 := t37;
    end;
    l0 := t38;
    t39 := l6;
    t40 := l0;
    t41 := Int64($0000000000989680);
    if Greater_equal_unsigned(t34, t35) then begin
      t53 := Int64($0000000000989680);
      t42 := t53;
    end else begin
      t54 := Int64($0000000000000000);
      t42 := t54;
    end;
    if Greater_equal_unsigned(t34, t35) then begin
      t55 := Subtract_narrow(t39, t35, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t43 := t55;
    end else begin
      t43 := t39;
    end;
    Push(a0, 4, t43, 'kava: out of memory'#10, 1);
    t44 := l4;
    t45 := Int64($0000000000000001);
    t46 := Add_i64(t44, t45, 'kava: i64 overflow'#10, 1);
    l4 := t46;
  end;
  t47 := l0;
  t48 := Int64($0000000000000000);
  if Greater_unsigned(t47, t48) then begin
    t49 := l0;
    Push(a0, 4, t49, 'kava: out of memory'#10, 1);
  end else begin
  end;
  Leave_call;
end;

procedure f1(a0: Int64; a1: Int64; l0: Int64);
var
  l1: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := Int64($0000000000000001);
    t3 := Add_i64(t1, t2, 'kava: i64 overflow'#10, 1);
    t4 := l0;
    if not (Less_signed(t3, t4)) then Break;
    t5 := a0;
    t6 := a1;
    f0(t5, t6);
    t7 := a1;
    t8 := a0;
    f0(t7, t8);
    t9 := l1;
    t10 := Int64($0000000000000002);
    t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    l1 := t11;
  end;
  t12 := l1;
  t13 := l0;
  if Less_signed(t12, t13) then begin
    t14 := a0;
    t15 := a1;
    f0(t14, t15);
  end else begin
  end;
  Leave_call;
end;

procedure f2(l0: Int64);
var
  l1: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
  t8: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($00000000000F4240);
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := Int64($0000000000000001);
    if not (Greater_unsigned(t1, t2)) then Break;
    t3 := l0;
    t4 := l1;
    if Less_unsigned(t3, t4) then begin
      t5 := Int64($0000000000000000);
      Print_unsigned(t5);
    end else begin
    end;
    t6 := l1;
    t7 := Int64($000000000000000A);
    t8 := Divide_unsigned(t6, t7, 'kava: division by zero'#10, 1);
    l1 := t8;
  end;
  Leave_call;
end;

procedure f3(a0: Int64);
var
  l0: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Length(a0);
  t1 := Int64($0000000000000001);
  t2 := Subtract_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  l0 := t2;
  while True do begin
    t3 := l0;
    t4 := Int64($0000000000000000);
    if not (Greater_signed(t3, t4)) then Break;
    t5 := l0;
    t6 := Length(a0);
    t7 := Int64($0000000000000001);
    t8 := Subtract_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    if Less_signed(t5, t8) then begin
      t9 := l0;
      t10 := Index(a0, t9, 'kava: index out of bounds'#10, 1);
      f2(t10);
    end else begin
    end;
    t11 := l0;
    t12 := Index(a0, t11, 'kava: index out of bounds'#10, 1);
    Print_unsigned(t12);
    t13 := l0;
    t14 := Int64($0000000000000001);
    t15 := Subtract_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    l0 := t15;
  end;
  t16 := Length(a0);
  t17 := Int64($0000000000000001);
  if Greater_signed(t16, t17) then begin
    t18 := Int64($0000000000000000);
    t19 := Index(a0, t18, 'kava: index out of bounds'#10, 1);
    f2(t19);
  end else begin
  end;
  t20 := Int64($0000000000000000);
  t21 := Index(a0, t20, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t21);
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
begin
  Size_array_table(4, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000989680);
  g0 := t0;
  t1 := Int64($00000000000F4240);
  g1 := t1;
  t2 := Int64($000000000000000A);
  g2 := t2;
  t3 := Int64($0000000000000000);
  g3 := t3;
  t4 := Int64($0000000000000000);
  Make_array(0, 4, [t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000001);
  Make_array(1, 4, [t5], 'kava: out of memory'#10, 1);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000001);
  t8 := Int64($00000000000003E7);
  f1(t6, t7, t8);
  t9 := Int64($0000000000000000);
  f3(t9);
  t10 := Int64($0000000000000000);
  t11 := Int64($000000000000002A);
  t12 := Int64($0000000000000005);
  Make_array(2, 4, [t10, t11, t12], 'kava: out of memory'#10, 1);
  t13 := Int64($0000000000000002);
  f3(t13);
  t14 := Int64($0000000000000007);
  Make_array(3, 4, [t14], 'kava: out of memory'#10, 1);
  t15 := Int64($0000000000000003);
  f3(t15);
end.
