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
  l16: Int64;
  l17: Int64;
  l18: Int64;
  l19: Int64;
  l20: Int64;
  l21: Int64;
  l22: Int64;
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
  t128: Int64;
  t129: Int64;
  t130: Int64;
  t131: Int64;
  t132: Int64;
  t133: Int64;
  t134: Int64;
  t135: Int64;
  t136: Int64;
  t137: Int64;
  t138: Int64;
  t139: Int64;
  t140: Int64;
  t141: Int64;
  t142: Int64;
  t143: Int64;
  t144: Int64;
  t145: Int64;
  t146: Int64;
  t147: Int64;
  t148: Int64;
  t149: Int64;
  t150: Int64;
  t151: Int64;
  t152: Int64;
  t153: Int64;
  t154: Int64;
  t155: Int64;
  t156: Int64;
  t157: Int64;
  t158: Int64;
  t159: Int64;
  t160: Int64;
  t161: Int64;
  t162: Int64;
  t163: Int64;
  t164: Int64;
  t165: Int64;
  t166: Int64;
  t167: Int64;
  t168: Int64;
  t169: Int64;
  t170: Int64;
  t171: Int64;
  t172: Int64;
  t173: Int64;
  t174: Int64;
  t175: Int64;
  t176: Int64;
  t177: Int64;
  t178: Int64;
  t179: Int64;
  t180: Int64;
  t181: Int64;
  t182: Int64;
  t183: Int64;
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
    l4 := t18;
    while True do begin
      t19 := l3;
      t20 := l4;
      if not (Less_signed(t19, t20)) then Break;
      t21 := l3;
      t22 := Index(a0, t21, 'kava: index out of bounds'#10, 1);
      t23 := l3;
      t24 := Index(a1, t23, 'kava: index out of bounds'#10, 1);
      t25 := Add_narrow(t22, t24, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t26 := l2;
      t27 := Add_narrow(t25, t26, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l5 := t27;
      t28 := l5;
      t29 := Int64($0000000000989680);
      if Greater_equal_unsigned(t28, t29) then begin
        t30 := Int64($0000000000000001);
        t32 := t30;
      end else begin
        t31 := Int64($0000000000000000);
        t32 := t31;
      end;
      l2 := t32;
      t33 := l3;
      t34 := l5;
      t35 := l2;
      t36 := Int64($0000000000989680);
      if Greater_equal_unsigned(t28, t29) then begin
        t166 := Int64($0000000000989680);
        t37 := t166;
      end else begin
        t167 := Int64($0000000000000000);
        t37 := t167;
      end;
      if Greater_equal_unsigned(t28, t29) then begin
        t168 := Subtract_narrow(t34, t29, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t38 := t168;
      end else begin
        t38 := t34;
      end;
      Assign_index(a0, t33, t38, 'kava: index out of bounds'#10, 1);
      t39 := l3;
      t40 := Int64($0000000000000001);
      t41 := Add_i64(t39, t40, 'kava: i64 overflow'#10, 1);
      l3 := t41;
    end;
    t42 := Length(a0);
    l6 := t42;
    t43 := Length(a1);
    l7 := t43;
    while True do begin
      t44 := l6;
      t45 := l7;
      if not (Less_signed(t44, t45)) then Break;
      t46 := l6;
      t47 := Index(a1, t46, 'kava: index out of bounds'#10, 1);
      t48 := l2;
      t49 := Add_narrow(t47, t48, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l8 := t49;
      t50 := l8;
      t51 := Int64($0000000000989680);
      if Greater_equal_unsigned(t50, t51) then begin
        t52 := Int64($0000000000000001);
        t54 := t52;
      end else begin
        t53 := Int64($0000000000000000);
        t54 := t53;
      end;
      l2 := t54;
      t55 := l8;
      t56 := l2;
      t57 := Int64($0000000000989680);
      if Greater_equal_unsigned(t50, t51) then begin
        t169 := Int64($0000000000989680);
        t58 := t169;
      end else begin
        t170 := Int64($0000000000000000);
        t58 := t170;
      end;
      if Greater_equal_unsigned(t50, t51) then begin
        t171 := Subtract_narrow(t55, t51, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t59 := t171;
      end else begin
        t59 := t55;
      end;
      Push(a0, 4, t59, 'kava: out of memory'#10, 1);
      t60 := l6;
      t61 := Int64($0000000000000001);
      t62 := Add_i64(t60, t61, 'kava: i64 overflow'#10, 1);
      l6 := t62;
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
    l11 := t68;
    while True do begin
      t69 := l10;
      t70 := l11;
      if not (Less_signed(t69, t70)) then Break;
      t71 := l10;
      t72 := Index(a1, t71, 'kava: index out of bounds'#10, 1);
      t73 := l10;
      t74 := Index(a0, t73, 'kava: index out of bounds'#10, 1);
      t75 := Add_narrow(t72, t74, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t76 := l9;
      t77 := Add_narrow(t75, t76, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l12 := t77;
      t78 := l12;
      t79 := Int64($0000000000989680);
      if Greater_equal_unsigned(t78, t79) then begin
        t80 := Int64($0000000000000001);
        t82 := t80;
      end else begin
        t81 := Int64($0000000000000000);
        t82 := t81;
      end;
      l9 := t82;
      t83 := l10;
      t84 := l12;
      t85 := l9;
      t86 := Int64($0000000000989680);
      if Greater_equal_unsigned(t78, t79) then begin
        t172 := Int64($0000000000989680);
        t87 := t172;
      end else begin
        t173 := Int64($0000000000000000);
        t87 := t173;
      end;
      if Greater_equal_unsigned(t78, t79) then begin
        t174 := Subtract_narrow(t84, t79, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t88 := t174;
      end else begin
        t88 := t84;
      end;
      Assign_index(a1, t83, t88, 'kava: index out of bounds'#10, 1);
      t89 := l10;
      t90 := Int64($0000000000000001);
      t91 := Add_i64(t89, t90, 'kava: i64 overflow'#10, 1);
      l10 := t91;
    end;
    t92 := Length(a1);
    l13 := t92;
    t93 := Length(a0);
    l14 := t93;
    while True do begin
      t94 := l13;
      t95 := l14;
      if not (Less_signed(t94, t95)) then Break;
      t96 := l13;
      t97 := Index(a0, t96, 'kava: index out of bounds'#10, 1);
      t98 := l9;
      t99 := Add_narrow(t97, t98, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l15 := t99;
      t100 := l15;
      t101 := Int64($0000000000989680);
      if Greater_equal_unsigned(t100, t101) then begin
        t102 := Int64($0000000000000001);
        t104 := t102;
      end else begin
        t103 := Int64($0000000000000000);
        t104 := t103;
      end;
      l9 := t104;
      t105 := l15;
      t106 := l9;
      t107 := Int64($0000000000989680);
      if Greater_equal_unsigned(t100, t101) then begin
        t175 := Int64($0000000000989680);
        t108 := t175;
      end else begin
        t176 := Int64($0000000000000000);
        t108 := t176;
      end;
      if Greater_equal_unsigned(t100, t101) then begin
        t177 := Subtract_narrow(t105, t101, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t109 := t177;
      end else begin
        t109 := t105;
      end;
      Push(a1, 4, t109, 'kava: out of memory'#10, 1);
      t110 := l13;
      t111 := Int64($0000000000000001);
      t112 := Add_i64(t110, t111, 'kava: i64 overflow'#10, 1);
      l13 := t112;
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
    t116 := Int64($0000000000000000);
    l16 := t116;
    t117 := Int64($0000000000000000);
    l17 := t117;
    t118 := Length(a0);
    l18 := t118;
    while True do begin
      t119 := l17;
      t120 := l18;
      if not (Less_signed(t119, t120)) then Break;
      t121 := l17;
      t122 := Index(a0, t121, 'kava: index out of bounds'#10, 1);
      t123 := l17;
      t124 := Index(a1, t123, 'kava: index out of bounds'#10, 1);
      t125 := Add_narrow(t122, t124, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      t126 := l16;
      t127 := Add_narrow(t125, t126, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l19 := t127;
      t128 := l19;
      t129 := Int64($0000000000989680);
      if Greater_equal_unsigned(t128, t129) then begin
        t130 := Int64($0000000000000001);
        t132 := t130;
      end else begin
        t131 := Int64($0000000000000000);
        t132 := t131;
      end;
      l16 := t132;
      t133 := l17;
      t134 := l19;
      t135 := l16;
      t136 := Int64($0000000000989680);
      if Greater_equal_unsigned(t128, t129) then begin
        t178 := Int64($0000000000989680);
        t137 := t178;
      end else begin
        t179 := Int64($0000000000000000);
        t137 := t179;
      end;
      if Greater_equal_unsigned(t128, t129) then begin
        t180 := Subtract_narrow(t134, t129, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t138 := t180;
      end else begin
        t138 := t134;
      end;
      Assign_index(a0, t133, t138, 'kava: index out of bounds'#10, 1);
      t139 := l17;
      t140 := Int64($0000000000000001);
      t141 := Add_i64(t139, t140, 'kava: i64 overflow'#10, 1);
      l17 := t141;
    end;
    t142 := Length(a0);
    l20 := t142;
    t143 := Length(a1);
    l21 := t143;
    while True do begin
      t144 := l20;
      t145 := l21;
      if not (Less_signed(t144, t145)) then Break;
      t146 := l20;
      t147 := Index(a1, t146, 'kava: index out of bounds'#10, 1);
      t148 := l16;
      t149 := Add_narrow(t147, t148, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
      l22 := t149;
      t150 := l22;
      t151 := Int64($0000000000989680);
      if Greater_equal_unsigned(t150, t151) then begin
        t152 := Int64($0000000000000001);
        t154 := t152;
      end else begin
        t153 := Int64($0000000000000000);
        t154 := t153;
      end;
      l16 := t154;
      t155 := l22;
      t156 := l16;
      t157 := Int64($0000000000989680);
      if Greater_equal_unsigned(t150, t151) then begin
        t181 := Int64($0000000000989680);
        t158 := t181;
      end else begin
        t182 := Int64($0000000000000000);
        t158 := t182;
      end;
      if Greater_equal_unsigned(t150, t151) then begin
        t183 := Subtract_narrow(t155, t151, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
        t159 := t183;
      end else begin
        t159 := t155;
      end;
      Push(a0, 4, t159, 'kava: out of memory'#10, 1);
      t160 := l20;
      t161 := Int64($0000000000000001);
      t162 := Add_i64(t160, t161, 'kava: i64 overflow'#10, 1);
      l20 := t162;
    end;
    t163 := l16;
    t164 := Int64($0000000000000000);
    if Greater_unsigned(t163, t164) then begin
      t165 := l16;
      Push(a0, 4, t165, 'kava: out of memory'#10, 1);
    end else begin
    end;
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
        t25 := l1;
        t26 := l2;
        if Less_unsigned(t25, t26) then begin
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
      t34 := l3;
      t35 := l4;
      if Less_unsigned(t34, t35) then begin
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
