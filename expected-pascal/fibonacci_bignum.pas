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

procedure f1(a0: Int64; a1: Int64; l0: Int64);
var
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
  l6: Int64;
  l7: Int64;
  l8: Int64;
  l9: Int64;
  l10: Int64;
  l11: Int64;
  l12: Int64;
  l13: Int64;
  l14: Int64;
  l15: Int64;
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
  t72: Int64;
  t73: Int64;
  t74: Int64;
  t75: Int64;
  t76: Int64;
  t77: Int64;
  t78: Int64;
  t79: Int64;
  t80: Int64;
  t81: Int64;
  t82: Int64;
  t83: Int64;
  t84: Int64;
  t85: Int64;
  t86: Int64;
  t87: Int64;
  t88: Int64;
  t89: Int64;
  t90: Int64;
  t91: Int64;
  t92: Int64;
  t93: Int64;
  t94: Int64;
  t95: Int64;
  t96: Int64;
  t97: Int64;
  t98: Int64;
  t99: Int64;
  t100: Int64;
  t101: Int64;
  t102: Int64;
  t103: Int64;
  t104: Int64;
  t105: Int64;
  t106: Int64;
  t107: Int64;
  t108: Int64;
  t109: Int64;
  t110: Int64;
  t111: Int64;
  t112: Int64;
  t113: Int64;
  t114: Int64;
  t115: Int64;
  t116: Int64;
  t117: Int64;
  t118: Int64;
  t119: Int64;
  t120: Int64;
  t121: Int64;
  t122: Int64;
  t123: Int64;
  t124: Int64;
  t125: Int64;
  t126: Int64;
  t127: Int64;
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
    t16 := Int64($0000000000000000);
    l2 := t16;
    t17 := Int64($0000000000000000);
    l3 := t17;
    t18 := Length(a0);
    l7 := t18;
    while True do begin
      t19 := l3;
      if not (Less_signed(t19, t18)) then Break;
      t21 := l3;
      t22 := Index(a0, t21, 'kava: index out of bounds'#10, 1);
      t23 := l3;
      t24 := Index(a1, t23, 'kava: index out of bounds'#10, 1);
      t25 := Add_narrow(t22, t24, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t26 := l2;
      t27 := Add_narrow(t25, t26, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l4 := t27;
      t29 := Int64($0000000000989680);
      if Greater_equal_unsigned(t27, t29) then begin
        t30 := Int64($0000000000000001);
        t32 := t30;
      end else begin
        t31 := Int64($0000000000000000);
        t32 := t31;
      end;
      l2 := t32;
      t33 := l3;
      t36 := Int64($0000000000989680);
      if Greater_equal_unsigned(t27, t29) then begin
        t116 := Int64($0000000000989680);
        t37 := t116;
      end else begin
        t117 := Int64($0000000000000000);
        t37 := t117;
      end;
      if Greater_equal_unsigned(t27, t29) then begin
        t118 := Subtract_narrow(t27, t29, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t38 := t118;
      end else begin
        t38 := t27;
      end;
      Assign_index(a0, t33, t38, 'kava: index out of bounds'#10, 1);
      t39 := l3;
      t40 := Int64($0000000000000001);
      t41 := Add_i64(t39, t40, 'kava: i64 overflow'#10, 1);
      l3 := t41;
    end;
    t42 := Length(a0);
    l5 := t42;
    t43 := Length(a1);
    l8 := t43;
    while True do begin
      t44 := l5;
      if not (Less_signed(t44, t43)) then Break;
      t46 := l5;
      t47 := Index(a1, t46, 'kava: index out of bounds'#10, 1);
      t48 := l2;
      t49 := Add_narrow(t47, t48, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l6 := t49;
      t51 := Int64($0000000000989680);
      if Greater_equal_unsigned(t49, t51) then begin
        t52 := Int64($0000000000000001);
        t54 := t52;
      end else begin
        t53 := Int64($0000000000000000);
        t54 := t53;
      end;
      l2 := t54;
      t57 := Int64($0000000000989680);
      if Greater_equal_unsigned(t49, t51) then begin
        t119 := Int64($0000000000989680);
        t58 := t119;
      end else begin
        t120 := Int64($0000000000000000);
        t58 := t120;
      end;
      if Greater_equal_unsigned(t49, t51) then begin
        t121 := Subtract_narrow(t49, t51, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t59 := t121;
      end else begin
        t59 := t49;
      end;
      Push(a0, 4, t59, 'kava: out of memory'#10, 1);
      t60 := l5;
      t61 := Int64($0000000000000001);
      t62 := Add_i64(t60, t61, 'kava: i64 overflow'#10, 1);
      l5 := t62;
    end;
    t63 := l2;
    t64 := Int64($0000000000000000);
    if Greater_unsigned(t63, t64) then begin
      t65 := l2;
      Push(a0, 4, t65, 'kava: out of memory'#10, 1);
    end else begin
    end;
    t7 := a1;
    t8 := a0;
    t66 := Int64($0000000000000000);
    l9 := t66;
    t67 := Int64($0000000000000000);
    l10 := t67;
    t68 := Length(a1);
    l14 := t68;
    while True do begin
      t69 := l10;
      if not (Less_signed(t69, t68)) then Break;
      t71 := l10;
      t72 := Index(a1, t71, 'kava: index out of bounds'#10, 1);
      t73 := l10;
      t74 := Index(a0, t73, 'kava: index out of bounds'#10, 1);
      t75 := Add_narrow(t72, t74, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t76 := l9;
      t77 := Add_narrow(t75, t76, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l11 := t77;
      t79 := Int64($0000000000989680);
      if Greater_equal_unsigned(t77, t79) then begin
        t80 := Int64($0000000000000001);
        t82 := t80;
      end else begin
        t81 := Int64($0000000000000000);
        t82 := t81;
      end;
      l9 := t82;
      t83 := l10;
      t86 := Int64($0000000000989680);
      if Greater_equal_unsigned(t77, t79) then begin
        t122 := Int64($0000000000989680);
        t87 := t122;
      end else begin
        t123 := Int64($0000000000000000);
        t87 := t123;
      end;
      if Greater_equal_unsigned(t77, t79) then begin
        t124 := Subtract_narrow(t77, t79, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t88 := t124;
      end else begin
        t88 := t77;
      end;
      Assign_index(a1, t83, t88, 'kava: index out of bounds'#10, 1);
      t89 := l10;
      t90 := Int64($0000000000000001);
      t91 := Add_i64(t89, t90, 'kava: i64 overflow'#10, 1);
      l10 := t91;
    end;
    t92 := Length(a1);
    l12 := t92;
    t93 := Length(a0);
    l15 := t93;
    while True do begin
      t94 := l12;
      if not (Less_signed(t94, t93)) then Break;
      t96 := l12;
      t97 := Index(a0, t96, 'kava: index out of bounds'#10, 1);
      t98 := l9;
      t99 := Add_narrow(t97, t98, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l13 := t99;
      t101 := Int64($0000000000989680);
      if Greater_equal_unsigned(t99, t101) then begin
        t102 := Int64($0000000000000001);
        t104 := t102;
      end else begin
        t103 := Int64($0000000000000000);
        t104 := t103;
      end;
      l9 := t104;
      t107 := Int64($0000000000989680);
      if Greater_equal_unsigned(t99, t101) then begin
        t125 := Int64($0000000000989680);
        t108 := t125;
      end else begin
        t126 := Int64($0000000000000000);
        t108 := t126;
      end;
      if Greater_equal_unsigned(t99, t101) then begin
        t127 := Subtract_narrow(t99, t101, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t109 := t127;
      end else begin
        t109 := t99;
      end;
      Push(a1, 4, t109, 'kava: out of memory'#10, 1);
      t110 := l12;
      t111 := Int64($0000000000000001);
      t112 := Add_i64(t110, t111, 'kava: i64 overflow'#10, 1);
      l12 := t112;
    end;
    t113 := l9;
    t114 := Int64($0000000000000000);
    if Greater_unsigned(t113, t114) then begin
      t115 := l9;
      Push(a1, 4, t115, 'kava: out of memory'#10, 1);
    end else begin
    end;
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
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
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
      l1 := t10;
      t22 := Int64($00000000000F4240);
      l2 := t22;
      while True do begin
        t23 := l2;
        t24 := Int64($0000000000000001);
        if not (Greater_unsigned(t23, t24)) then Break;
        t26 := l2;
        if Less_unsigned(t10, t26) then begin
          t27 := Int64($0000000000000000);
          Print_unsigned(t27);
        end else begin
        end;
        t28 := l2;
        t29 := Int64($000000000000000A);
        t30 := Divide_unsigned(t28, t29, 'kava: division by zero'#10, 1);
        l2 := t30;
      end;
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
    l3 := t19;
    t31 := Int64($00000000000F4240);
    l4 := t31;
    while True do begin
      t32 := l4;
      t33 := Int64($0000000000000001);
      if not (Greater_unsigned(t32, t33)) then Break;
      t35 := l4;
      if Less_unsigned(t19, t35) then begin
        t36 := Int64($0000000000000000);
        Print_unsigned(t36);
      end else begin
      end;
      t37 := l4;
      t38 := Int64($000000000000000A);
      t39 := Divide_unsigned(t37, t38, 'kava: division by zero'#10, 1);
      l4 := t39;
    end;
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
