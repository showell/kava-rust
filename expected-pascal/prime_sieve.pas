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
  t64: Int64;
  t65: Int64;
  t66: Int64;
  t67: Int64;
  t68: Int64;
  t69: Int64;
  t70: Int64;
  t71: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Size_string_table(3);
  Set_string_lit(0, ' ');
  Set_string_lit(1, '');
  Set_string_lit(2, ' primes <= ');
  t0 := Int64($00000000000000C8);
  g0 := t0;
  Make_array(0, 1, [], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($00000000000000C8);
  t3 := Int64($0000000000000001);
  t4 := Int64($00000000000000C9);
  g8 := t4;
  while True do begin
    t5 := g1;
    if not (Less_signed(t5, t4)) then Break;
    t7 := g1;
    t8 := Int64($0000000000000002);
    if Less_signed(t7, t8) then begin
      t9 := Int64($0000000000000001);
      t11 := t9;
    end else begin
      t10 := Int64($0000000000000000);
      t11 := t10;
    end;
    Push(Int64($0000000000000000), 1, t11, 'kava: out of memory'#10, 1);
    t12 := g1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    g1 := t14;
  end;
  t15 := Int64($0000000000000002);
  g2 := t15;
  t16 := Int64($0000000000000000);
  g3 := t16;
  while True do begin
    t17 := g2;
    t18 := g2;
    t19 := Multiply_i64(t17, t18, 'kava: i64 overflow'#10, 1);
    t20 := Int64($00000000000000C8);
    if not (Less_equal_signed(t19, t20)) then Break;
    t21 := g2;
    t22 := Index(Int64($0000000000000000), t21, 'kava: index out of bounds'#10, 1);
    t23 := Int64($0000000000000000);
    if Equal_integer(t22, t23) then begin
      t24 := g2;
      t25 := g2;
      t26 := Multiply_i64(t24, t25, 'kava: i64 overflow'#10, 1);
      g3 := t26;
      while True do begin
        t27 := g3;
        t28 := Int64($00000000000000C8);
        if not (Less_equal_signed(t27, t28)) then Break;
        t29 := g3;
        t30 := Int64($0000000000000001);
        Assign_index(Int64($0000000000000000), t29, t30, 'kava: index out of bounds'#10, 1);
        t31 := g3;
        t32 := g2;
        t33 := Add_i64(t31, t32, 'kava: i64 overflow'#10, 1);
        g3 := t33;
      end;
    end else begin
    end;
    t34 := g2;
    t35 := Int64($0000000000000001);
    t36 := Add_i64(t34, t35, 'kava: i64 overflow'#10, 1);
    g2 := t36;
  end;
  t37 := Int64($0000000000000000);
  g4 := t37;
  t38 := Int64($0000000000000000);
  g5 := t38;
  t39 := Int64($000000000000000A);
  g6 := t39;
  t40 := Int64($0000000000000002);
  g7 := t40;
  t41 := Int64($00000000000000C8);
  t42 := Int64($0000000000000001);
  t43 := Int64($00000000000000C9);
  g9 := t43;
  while True do begin
    t44 := g7;
    if not (Less_signed(t44, t43)) then Break;
    t46 := g7;
    t47 := Index(Int64($0000000000000000), t46, 'kava: index out of bounds'#10, 1);
    t48 := Int64($0000000000000000);
    if Equal_integer(t47, t48) then begin
      t49 := g5;
      t50 := Int64($0000000000000000);
      if Greater_signed(t49, t50) then begin
        t51 := Int64($0000000000000000);
        Print_string(t51);
      end else begin
      end;
      t52 := g7;
      Print_signed(t52);
      t53 := g4;
      t54 := Int64($0000000000000001);
      t55 := Add_i64(t53, t54, 'kava: i64 overflow'#10, 1);
      g4 := t55;
      t56 := g5;
      t57 := Int64($0000000000000001);
      t58 := Add_i64(t56, t57, 'kava: i64 overflow'#10, 1);
      g5 := t58;
      if Equal_integer(t58, t39) then begin
        t61 := Int64($0000000000000001);
        Print_string_newline(t61);
        t62 := Int64($0000000000000000);
        g5 := t62;
      end else begin
      end;
    end else begin
    end;
    t63 := g7;
    t64 := Int64($0000000000000001);
    t65 := Add_i64(t63, t64, 'kava: i64 overflow'#10, 1);
    g7 := t65;
  end;
  t66 := g5;
  t67 := Int64($0000000000000000);
  if Greater_signed(t66, t67) then begin
    t68 := Int64($0000000000000001);
    Print_string_newline(t68);
  end else begin
  end;
  t69 := g4;
  Print_signed(t69);
  t70 := Int64($0000000000000002);
  Print_string(t70);
  t71 := Int64($00000000000000C8);
  Print_signed_newline(t71);
end.
