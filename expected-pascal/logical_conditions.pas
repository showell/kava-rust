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
procedure f0(l0: Int64); forward;
function f1(l0: Int64): Int64; forward;
function f2(a0: Int64; l0: Int64): Int64; forward;

procedure f0(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  Leave_call;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := l0;
  Leave_call;
  Result := t1;
  Exit;
end;

function f2(a0: Int64; l0: Int64): Int64;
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
    t2 := Length(a0);
    if Less_signed(t1, t2) then begin
      t3 := l1;
      t4 := Index(a0, t3, 'kava: index out of bounds'#10, 1);
      t5 := l0;
      if Not_equal_integer(t4, t5) then begin
        t6 := Int64($0000000000000001);
        t8 := t6;
      end else begin
        t7 := Int64($0000000000000000);
        t8 := t7;
      end;
      t10 := t8;
    end else begin
      t9 := Int64($0000000000000000);
      t10 := t9;
    end;
    t11 := Int64($0000000000000000);
    if not (Not_equal_integer(t10, t11)) then Break;
    t12 := l1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    l1 := t14;
  end;
  t15 := l1;
  Leave_call;
  Result := t15;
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
  t184: Int64;
  t185: Int64;
  t186: Int64;
  t187: Int64;
  t188: Int64;
  t189: Int64;
  t190: Int64;
  t191: Int64;
  t192: Int64;
  t193: Int64;
  t194: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000001);
  if Equal_integer(t3, t4) then begin
    t5 := Int64($0000000000000001);
    t15 := t5;
  end else begin
    t6 := Int64($0000000000000002);
    t7 := Int64($0000000000000000);
    if Equal_integer(t6, t7) then begin
      t8 := Int64($0000000000000003);
      t9 := Int64($0000000000000000);
      if Equal_integer(t8, t9) then begin
        t10 := Int64($0000000000000001);
        t12 := t10;
      end else begin
        t11 := Int64($0000000000000000);
        t12 := t11;
      end;
      t14 := t12;
    end else begin
      t13 := Int64($0000000000000000);
      t14 := t13;
    end;
    t15 := t14;
  end;
  t16 := Int64($0000000000000000);
  if Not_equal_integer(t15, t16) then begin
    t17 := Int64($0000000000000065);
    f0(t17);
  end else begin
  end;
  t18 := Int64($0000000000000001);
  t19 := Int64($0000000000000002);
  if Not_equal_integer(t18, t19) then begin
    t20 := Int64($0000000000000002);
    t21 := Int64($0000000000000002);
    if Equal_integer(t20, t21) then begin
      t22 := Int64($0000000000000001);
      t24 := t22;
    end else begin
      t23 := Int64($0000000000000000);
      t24 := t23;
    end;
    t26 := t24;
  end else begin
    t25 := Int64($0000000000000000);
    t26 := t25;
  end;
  t27 := Int64($0000000000000000);
  if Not_equal_integer(t26, t27) then begin
    t28 := Int64($0000000000000066);
    f0(t28);
  end else begin
  end;
  t29 := Int64($0000000000000001);
  t30 := Int64($0000000000000002);
  if Equal_integer(t29, t30) then begin
    t31 := Int64($0000000000000001);
    t37 := t31;
  end else begin
    t32 := Int64($0000000000000002);
    t33 := Int64($0000000000000003);
    if Equal_integer(t32, t33) then begin
      t34 := Int64($0000000000000001);
      t36 := t34;
    end else begin
      t35 := Int64($0000000000000000);
      t36 := t35;
    end;
    t37 := t36;
  end;
  t38 := Int64($0000000000000000);
  if Equal_integer(t37, t38) then begin
    t39 := Int64($0000000000000067);
    f0(t39);
  end else begin
  end;
  t40 := Int64($0000000000000000);
  g0 := t40;
  t41 := Int64($000000000000000A);
  g1 := t41;
  t43 := Int64($0000000000000000);
  if Not_equal_integer(t40, t43) then begin
    t46 := Divide_signed(t41, t40, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    t47 := Int64($0000000000000001);
    if Greater_signed(t46, t47) then begin
      t48 := Int64($0000000000000001);
      t50 := t48;
    end else begin
      t49 := Int64($0000000000000000);
      t50 := t49;
    end;
    t52 := t50;
  end else begin
    t51 := Int64($0000000000000000);
    t52 := t51;
  end;
  t53 := Int64($0000000000000000);
  if Not_equal_integer(t52, t53) then begin
    t54 := Int64($00000000000003E7);
    f0(t54);
  end else begin
    t55 := Int64($00000000000000C9);
    f0(t55);
  end;
  t56 := g0;
  t57 := Int64($0000000000000000);
  if Equal_integer(t56, t57) then begin
    t58 := Int64($0000000000000001);
    t66 := t58;
  end else begin
    t59 := g1;
    t60 := g0;
    t61 := Divide_signed(t59, t60, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    t62 := Int64($0000000000000001);
    if Greater_signed(t61, t62) then begin
      t63 := Int64($0000000000000001);
      t65 := t63;
    end else begin
      t64 := Int64($0000000000000000);
      t65 := t64;
    end;
    t66 := t65;
  end;
  t67 := Int64($0000000000000000);
  if Not_equal_integer(t66, t67) then begin
    t68 := Int64($00000000000000CA);
    f0(t68);
  end else begin
  end;
  t69 := g0;
  t70 := Int64($0000000000000000);
  if Not_equal_integer(t69, t70) then begin
    t71 := g1;
    t72 := g0;
    t73 := Divide_signed(t71, t72, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    t74 := Int64($0000000000000001);
    if Greater_signed(t73, t74) then begin
      t75 := Int64($0000000000000001);
      t77 := t75;
    end else begin
      t76 := Int64($0000000000000000);
      t77 := t76;
    end;
    t79 := t77;
  end else begin
    t78 := Int64($0000000000000000);
    t79 := t78;
  end;
  t80 := Int64($0000000000000000);
  if Not_equal_integer(t79, t80) then begin
    t81 := Int64($00000000000003E7);
    t83 := t81;
  end else begin
    t82 := Int64($00000000000000CB);
    t83 := t82;
  end;
  g2 := t83;
  Print_signed_newline(t83);
  t85 := g0;
  t86 := Int64($0000000000000000);
  if Equal_integer(t85, t86) then begin
    t87 := Int64($0000000000000001);
    t95 := t87;
  end else begin
    t88 := g1;
    t89 := g0;
    t90 := Divide_signed(t88, t89, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
    t91 := Int64($0000000000000001);
    if Greater_signed(t90, t91) then begin
      t92 := Int64($0000000000000001);
      t94 := t92;
    end else begin
      t93 := Int64($0000000000000000);
      t94 := t93;
    end;
    t95 := t94;
  end;
  t96 := Int64($0000000000000000);
  if Not_equal_integer(t95, t96) then begin
    t97 := Int64($00000000000000CC);
    t99 := t97;
  end else begin
    t98 := Int64($00000000000003E7);
    t99 := t98;
  end;
  g3 := t99;
  Print_signed_newline(t99);
  t101 := Int64($0000000000000001);
  g4 := t101;
  t102 := g0;
  t103 := Int64($0000000000000001);
  if Equal_integer(t102, t103) then begin
    t105 := f1(t101);
    t106 := Int64($0000000000000001);
    if Equal_integer(t105, t106) then begin
      t107 := Int64($0000000000000001);
      t109 := t107;
    end else begin
      t108 := Int64($0000000000000000);
      t109 := t108;
    end;
    t111 := t109;
  end else begin
    t110 := Int64($0000000000000000);
    t111 := t110;
  end;
  t112 := Int64($0000000000000000);
  if Not_equal_integer(t111, t112) then begin
    t113 := Int64($00000000000003E7);
    f0(t113);
  end else begin
  end;
  t114 := g4;
  t115 := Int64($0000000000000001);
  if Equal_integer(t114, t115) then begin
    t116 := Int64($0000000000000001);
    t123 := t116;
  end else begin
    t117 := Int64($0000000000000002);
    t118 := f1(t117);
    t119 := Int64($0000000000000002);
    if Equal_integer(t118, t119) then begin
      t120 := Int64($0000000000000001);
      t122 := t120;
    end else begin
      t121 := Int64($0000000000000000);
      t122 := t121;
    end;
    t123 := t122;
  end;
  t124 := Int64($0000000000000000);
  if Not_equal_integer(t123, t124) then begin
    t125 := Int64($000000000000012D);
    f0(t125);
  end else begin
  end;
  t126 := g4;
  t127 := Int64($0000000000000001);
  if Equal_integer(t126, t127) then begin
    t128 := Int64($0000000000000003);
    t129 := f1(t128);
    t130 := Int64($0000000000000003);
    if Equal_integer(t129, t130) then begin
      t131 := Int64($0000000000000001);
      t133 := t131;
    end else begin
      t132 := Int64($0000000000000000);
      t133 := t132;
    end;
    t135 := t133;
  end else begin
    t134 := Int64($0000000000000000);
    t135 := t134;
  end;
  t136 := Int64($0000000000000000);
  if Not_equal_integer(t135, t136) then begin
    t137 := Int64($000000000000012E);
    f0(t137);
  end else begin
  end;
  t138 := g0;
  t139 := Int64($0000000000000001);
  if Equal_integer(t138, t139) then begin
    t140 := Int64($0000000000000001);
    t147 := t140;
  end else begin
    t141 := g1;
    t142 := f1(t141);
    t143 := Int64($000000000000000A);
    if Equal_integer(t142, t143) then begin
      t144 := Int64($0000000000000001);
      t146 := t144;
    end else begin
      t145 := Int64($0000000000000000);
      t146 := t145;
    end;
    t147 := t146;
  end;
  t148 := Int64($0000000000000000);
  if Not_equal_integer(t147, t148) then begin
    t149 := Int64($000000000000012F);
    f0(t149);
  end else begin
  end;
  t150 := Length(Int64($0000000000000000));
  Print_signed_newline(t150);
  t151 := Int64($0000000000000000);
  t152 := Index(Int64($0000000000000000), t151, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t152);
  t153 := Int64($0000000000000001);
  t154 := Index(Int64($0000000000000000), t153, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t154);
  t155 := Int64($0000000000000004);
  t156 := Int64($0000000000000008);
  t157 := Int64($000000000000000F);
  t158 := Int64($0000000000000010);
  t159 := Int64($0000000000000017);
  t160 := Int64($000000000000002A);
  Make_array(1, 8, [t155, t156, t157, t158, t159, t160], 'kava: out of memory'#10, 1);
  t161 := Int64($0000000000000010);
  g5 := t161;
  t162 := Int64($000000000000005A);
  g6 := t162;
  t163 := Int64($0000000000000001);
  t165 := f2(t163, t161);
  Print_signed_newline(t165);
  t166 := Int64($0000000000000001);
  t167 := g6;
  t168 := f2(t166, t167);
  Print_signed_newline(t168);
  t169 := Int64($0000000000000000);
  g7 := t169;
  t172 := Divide_f64(t169, t169);
  g8 := t172;
  t174 := Int64($3FF0000000000000);
  if Less_f64(t172, t174) then begin
    t175 := Int64($0000000000000001);
    t177 := t175;
  end else begin
    t176 := Int64($0000000000000000);
    t177 := t176;
  end;
  t178 := Int64($0000000000000000);
  if Equal_integer(t177, t178) then begin
    t179 := Int64($0000000000000191);
    f0(t179);
  end else begin
  end;
  t180 := g8;
  t181 := g8;
  if Equal_f64(t180, t181) then begin
    t182 := Int64($0000000000000001);
    t184 := t182;
  end else begin
    t183 := Int64($0000000000000000);
    t184 := t183;
  end;
  t185 := Int64($0000000000000000);
  if Equal_integer(t184, t185) then begin
    t186 := Int64($0000000000000192);
    f0(t186);
  end else begin
  end;
  t187 := g8;
  t188 := g8;
  if Not_equal_f64(t187, t188) then begin
    t189 := Int64($0000000000000001);
    t191 := t189;
  end else begin
    t190 := Int64($0000000000000000);
    t191 := t190;
  end;
  t192 := Int64($0000000000000000);
  if Equal_integer(t191, t192) then begin
    t193 := Int64($00000000000003E7);
    f0(t193);
  end else begin
    t194 := Int64($0000000000000193);
    f0(t194);
  end;
end.
