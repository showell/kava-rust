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
procedure f0(a0: Int64; a1: Int64); forward;
procedure f1(l0: Int64); forward;
procedure f2(l0: Int64; a0: Int64); forward;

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
  l5 := t2;
  while True do begin
    t3 := l1;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    t7 := l1;
    t8 := Index(a1, t7, 'kava: index out of bounds'#10, 1);
    t9 := Add_narrow(t6, t8, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    t10 := l0;
    t11 := Add_narrow(t9, t10, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    l2 := t11;
    t13 := Int64($0000000000989680);
    if Greater_equal_unsigned(t11, t13) then begin
      t14 := Int64($0000000000000001);
      t16 := t14;
    end else begin
      t15 := Int64($0000000000000000);
      t16 := t15;
    end;
    l0 := t16;
    t17 := l1;
    t20 := Int64($0000000000989680);
    if Greater_equal_unsigned(t11, t13) then begin
      t50 := Int64($0000000000989680);
      t21 := t50;
    end else begin
      t51 := Int64($0000000000000000);
      t21 := t51;
    end;
    if Greater_equal_unsigned(t11, t13) then begin
      t52 := Subtract_narrow(t11, t13, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t22 := t52;
    end else begin
      t22 := t11;
    end;
    Assign_index(a0, t17, t22, 'kava: index out of bounds'#10, 1);
    t23 := l1;
    t24 := Int64($0000000000000001);
    t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
    l1 := t25;
  end;
  t26 := Length(a0);
  l3 := t26;
  t27 := Length(a1);
  l6 := t27;
  while True do begin
    t28 := l3;
    if not (Less_signed(t28, t27)) then Break;
    t30 := l3;
    t31 := Index(a1, t30, 'kava: index out of bounds'#10, 1);
    t32 := l0;
    t33 := Add_narrow(t31, t32, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    l4 := t33;
    t35 := Int64($0000000000989680);
    if Greater_equal_unsigned(t33, t35) then begin
      t36 := Int64($0000000000000001);
      t38 := t36;
    end else begin
      t37 := Int64($0000000000000000);
      t38 := t37;
    end;
    l0 := t38;
    t41 := Int64($0000000000989680);
    if Greater_equal_unsigned(t33, t35) then begin
      t53 := Int64($0000000000989680);
      t42 := t53;
    end else begin
      t54 := Int64($0000000000000000);
      t42 := t54;
    end;
    if Greater_equal_unsigned(t33, t35) then begin
      t55 := Subtract_narrow(t33, t35, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t43 := t55;
    end else begin
      t43 := t33;
    end;
    Push(a0, 4, t43, 'kava: out of memory'#10, 1);
    t44 := l3;
    t45 := Int64($0000000000000001);
    t46 := Add_i64(t44, t45, 'kava: i64 overflow'#10, 1);
    l3 := t46;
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

procedure f1(l0: Int64);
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

procedure f2(l0: Int64; a0: Int64);
var
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  Print_string(t0);
  t1 := l0;
  Print_signed(t1);
  t2 := Int64($0000000000000001);
  Print_string(t2);
  t3 := Length(a0);
  t4 := Int64($0000000000000001);
  t5 := Subtract_i64(t3, t4, 'kava: i64 overflow'#10, 1);
  l1 := t5;
  while True do begin
    t6 := l1;
    t7 := Int64($0000000000000000);
    if not (Greater_signed(t6, t7)) then Break;
    t8 := l1;
    t9 := Length(a0);
    t10 := Int64($0000000000000001);
    t11 := Subtract_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    if Less_signed(t8, t11) then begin
      t12 := l1;
      t13 := Index(a0, t12, 'kava: index out of bounds'#10, 1);
      l2 := t13;
      t25 := Int64($00000000000F4240);
      l3 := t25;
      while True do begin
        t26 := l3;
        t27 := Int64($0000000000000001);
        if not (Greater_unsigned(t26, t27)) then Break;
        t29 := l3;
        if Less_unsigned(t13, t29) then begin
          t30 := Int64($0000000000000000);
          Print_unsigned(t30);
        end else begin
        end;
        t31 := l3;
        t32 := Int64($000000000000000A);
        t33 := Divide_unsigned(t31, t32, 'kava: division by zero'#10, 1);
        l3 := t33;
      end;
    end else begin
    end;
    t14 := l1;
    t15 := Index(a0, t14, 'kava: index out of bounds'#10, 1);
    Print_unsigned(t15);
    t16 := l1;
    t17 := Int64($0000000000000001);
    t18 := Subtract_i64(t16, t17, 'kava: i64 overflow'#10, 1);
    l1 := t18;
  end;
  t19 := Length(a0);
  t20 := Int64($0000000000000001);
  if Greater_signed(t19, t20) then begin
    t21 := Int64($0000000000000000);
    t22 := Index(a0, t21, 'kava: index out of bounds'#10, 1);
    l4 := t22;
    t34 := Int64($00000000000F4240);
    l5 := t34;
    while True do begin
      t35 := l5;
      t36 := Int64($0000000000000001);
      if not (Greater_unsigned(t35, t36)) then Break;
      t38 := l5;
      if Less_unsigned(t22, t38) then begin
        t39 := Int64($0000000000000000);
        Print_unsigned(t39);
      end else begin
      end;
      t40 := l5;
      t41 := Int64($000000000000000A);
      t42 := Divide_unsigned(t40, t41, 'kava: division by zero'#10, 1);
      l5 := t42;
    end;
  end else begin
  end;
  t23 := Int64($0000000000000000);
  t24 := Index(a0, t23, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t24);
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
  t28: Int64;
  t29: Int64;
  t30: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'F(');
  Set_string_lit(1, ') = ');
  t0 := Int64($0000000000989680);
  g0 := t0;
  t1 := Int64($00000000000F4240);
  g1 := t1;
  t2 := Int64($000000000000000A);
  g2 := t2;
  t3 := Int64($0000000000000000);
  g3 := t3;
  t4 := Int64($0000000000000064);
  g4 := t4;
  t5 := Int64($0000000000000000);
  Make_array(0, 4, [t5], 'kava: out of memory'#10, 1);
  t6 := Int64($0000000000000001);
  Make_array(1, 4, [t6], 'kava: out of memory'#10, 1);
  t7 := Int64($0000000000000000);
  g5 := t7;
  t8 := Int64($0000000000000000);
  t9 := Int64($0000000000000000);
  f2(t8, t9);
  t10 := Int64($0000000000000001);
  t11 := Int64($0000000000000001);
  f2(t10, t11);
  t12 := Int64($0000000000000002);
  g5 := t12;
  while True do begin
    t13 := g5;
    t14 := Int64($0000000000000064);
    if not (Less_equal_signed(t13, t14)) then Break;
    t15 := Int64($0000000000000000);
    t16 := Int64($0000000000000001);
    f0(t15, t16);
    t17 := g5;
    t18 := Int64($0000000000000000);
    f2(t17, t18);
    t19 := g5;
    t20 := Int64($0000000000000001);
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    g5 := t21;
    t23 := Int64($0000000000000064);
    if Greater_signed(t21, t23) then begin
      Break;
    end else begin
    end;
    t24 := Int64($0000000000000001);
    t25 := Int64($0000000000000000);
    f0(t24, t25);
    t26 := g5;
    t27 := Int64($0000000000000001);
    f2(t26, t27);
    t28 := g5;
    t29 := Int64($0000000000000001);
    t30 := Add_i64(t28, t29, 'kava: i64 overflow'#10, 1);
    g5 := t30;
  end;
end.
