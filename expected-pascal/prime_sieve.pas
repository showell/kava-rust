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
  t56: Int64;
  t57: Int64;
  t58: Int64;
  t59: Int64;
  t60: Int64;
  t61: Int64;
  t62: Int64;
  t63: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Size_string_table(3);
  Set_string_lit(0, ' ');
  Set_string_lit(1, '');
  Set_string_lit(2, ' primes <= ');
  Make_array(0, 1, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($00000000000000C9);
    if not (Less_signed(t1, t2)) then Break;
    t3 := g0;
    t4 := Int64($0000000000000002);
    if Less_signed(t3, t4) then begin
      t5 := Int64($0000000000000001);
      t7 := t5;
    end else begin
      t6 := Int64($0000000000000000);
      t7 := t6;
    end;
    Push(Int64($0000000000000000), 1, t7, 'kava: out of memory'#10, 1);
    t8 := g0;
    t9 := Int64($0000000000000001);
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    g0 := t10;
  end;
  t11 := Int64($0000000000000002);
  g1 := t11;
  t12 := Int64($0000000000000000);
  g2 := t12;
  while True do begin
    t13 := g1;
    t14 := g1;
    t15 := Multiply_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    t16 := Int64($00000000000000C8);
    if not (Less_equal_signed(t15, t16)) then Break;
    t17 := g1;
    t18 := Index(Int64($0000000000000000), t17, 'kava: index out of bounds'#10, 1);
    t19 := Int64($0000000000000000);
    if Equal_integer(t18, t19) then begin
      t20 := g1;
      t21 := g1;
      t22 := Multiply_i64(t20, t21, 'kava: i64 overflow'#10, 1);
      g2 := t22;
      while True do begin
        t23 := g2;
        t24 := Int64($00000000000000C8);
        if not (Less_equal_signed(t23, t24)) then Break;
        t25 := g2;
        t26 := Int64($0000000000000001);
        Assign_index(Int64($0000000000000000), t25, t26, 'kava: index out of bounds'#10, 1);
        t27 := g2;
        t28 := g1;
        t29 := Add_i64(t27, t28, 'kava: i64 overflow'#10, 1);
        g2 := t29;
      end;
    end else begin
    end;
    t30 := g1;
    t31 := Int64($0000000000000001);
    t32 := Add_i64(t30, t31, 'kava: i64 overflow'#10, 1);
    g1 := t32;
  end;
  t33 := Int64($0000000000000000);
  g3 := t33;
  t34 := Int64($0000000000000000);
  g4 := t34;
  t35 := Int64($0000000000000002);
  g5 := t35;
  while True do begin
    t36 := g5;
    t37 := Int64($00000000000000C9);
    if not (Less_signed(t36, t37)) then Break;
    t38 := g5;
    t39 := Index(Int64($0000000000000000), t38, 'kava: index out of bounds'#10, 1);
    t40 := Int64($0000000000000000);
    if Equal_integer(t39, t40) then begin
      t41 := g4;
      t42 := Int64($0000000000000000);
      if Greater_signed(t41, t42) then begin
        t43 := Int64($0000000000000000);
        Print_string(t43);
      end else begin
      end;
      t44 := g5;
      Print_signed(t44);
      t45 := g3;
      t46 := Int64($0000000000000001);
      t47 := Add_i64(t45, t46, 'kava: i64 overflow'#10, 1);
      g3 := t47;
      t48 := g4;
      t49 := Int64($0000000000000001);
      t50 := Add_i64(t48, t49, 'kava: i64 overflow'#10, 1);
      g4 := t50;
      t52 := Int64($000000000000000A);
      if Equal_integer(t50, t52) then begin
        t53 := Int64($0000000000000001);
        Print_string_newline(t53);
        t54 := Int64($0000000000000000);
        g4 := t54;
      end else begin
      end;
    end else begin
    end;
    t55 := g5;
    t56 := Int64($0000000000000001);
    t57 := Add_i64(t55, t56, 'kava: i64 overflow'#10, 1);
    g5 := t57;
  end;
  t58 := g4;
  t59 := Int64($0000000000000000);
  if Greater_signed(t58, t59) then begin
    t60 := Int64($0000000000000001);
    Print_string_newline(t60);
  end else begin
  end;
  t61 := g3;
  Print_signed(t61);
  t62 := Int64($0000000000000002);
  Print_string(t62);
  t63 := Int64($00000000000000C8);
  Print_signed_newline(t63);
end.
