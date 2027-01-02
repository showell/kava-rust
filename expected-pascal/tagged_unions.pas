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
  g10: Int64;
  g11: Int64;
  g12: Int64;
  g13: Int64;
  g14: Int64;
  g15: Int64;
  g16: Int64;
  g17: Int64;
  g18: Int64;
  g19: Int64;
  g20: Int64;
  g21: Int64;
  g22: Int64;
  g23: Int64;
  g24: Int64;
  g25: Int64;
  g26: Int64;
  g27: Int64;
  g28: Int64;
  g29: Int64;
  g30: Int64;
  g31: Int64;
  g32: Int64;
  g33: Int64;
  g34: Int64;
  g35: Int64;
  g36: Int64;
function f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64): Int64; forward;
procedure f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64; var r5: Int64; var r6: Int64); forward;
function f2(a0: Int64; a1: Int64; a2: Int64; a3: Int64; a4: Int64; a5: Int64; a6: Int64): Int64; forward;
function f3(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64; l9: Int64; l10: Int64; l11: Int64; l12: Int64; l13: Int64; l14: Int64; l15: Int64; l16: Int64; l17: Int64; l18: Int64; l19: Int64; l20: Int64; l21: Int64; l22: Int64; l23: Int64; l24: Int64; l25: Int64; l26: Int64; l27: Int64; l28: Int64; l29: Int64; l30: Int64; l31: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64): Int64;
var
  l7: Int64;
  l8: Int64;
  l9: Int64;
  l10: Int64;
  l11: Int64;
  l12: Int64;
  l13: Int64;
  l14: Int64;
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
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := l4;
  t5 := l5;
  t6 := l6;
  t30 := Int64($0000000000000000);
  if Equal_integer(t0, t30) then begin
    t7 := Int64($0000000000000000);
    Leave_call;
    Result := t7;
    Exit;
  end else begin
    t29 := Int64($0000000000000001);
    if Equal_integer(t0, t29) then begin
      l7 := t3;
      t10 := Multiply_f64(t3, t3);
      Leave_call;
      Result := t10;
      Exit;
    end else begin
      t28 := Int64($0000000000000002);
      if Equal_integer(t0, t28) then begin
        l8 := t3;
        l9 := t4;
        l10 := t5;
        l11 := t6;
        t13 := Subtract_f64(t5, t3);
        t16 := Subtract_f64(t6, t4);
        t17 := Multiply_f64(t13, t16);
        Leave_call;
        Result := t17;
        Exit;
      end else begin
        t27 := Int64($0000000000000003);
        if Equal_integer(t0, t27) then begin
          l12 := t1;
          l13 := t2;
          t19 := To_f64_unsigned(t1);
          t21 := String_length(t2);
          t22 := To_f64_signed(t21);
          t23 := Add_f64(t19, t22);
          Leave_call;
          Result := t23;
          Exit;
        end else begin
          l14 := t1;
          t25 := String_length(t1);
          t26 := To_f64_signed(t25);
          Leave_call;
          Result := t26;
          Exit;
        end;
      end;
    end;
  end;
end;

procedure f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64; var r5: Int64; var r6: Int64);
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := l4;
  t5 := l5;
  t6 := l6;
  t63 := Int64($0000000000000000);
  if Equal_integer(t0, t63) then begin
    t7 := Int64($0000000000000000);
    t8 := Int64($0000000000000000);
    t9 := Int64($0000000000000000);
    t10 := Int64($0000000000000000);
    t11 := Int64($0000000000000000);
    t12 := Int64($0000000000000000);
    t13 := Int64($0000000000000000);
    r0 := t7;
    r1 := t8;
    r2 := t9;
    r3 := t10;
    r4 := t11;
    r5 := t12;
    r6 := t13;
    Leave_call;
    Exit;
  end else begin
    t62 := Int64($0000000000000001);
    if Equal_integer(t0, t62) then begin
      l8 := t3;
      t14 := Int64($0000000000000001);
      t16 := l7;
      t17 := Multiply_f64(t3, t16);
      t18 := Int64($0000000000000000);
      t19 := Int64($0000000000000000);
      t20 := Int64($0000000000000000);
      t21 := Int64($0000000000000000);
      t22 := Int64($0000000000000000);
      r0 := t14;
      r1 := t18;
      r2 := t19;
      r3 := t17;
      r4 := t20;
      r5 := t21;
      r6 := t22;
      Leave_call;
      Exit;
    end else begin
      t61 := Int64($0000000000000002);
      if Equal_integer(t0, t61) then begin
        l9 := t3;
        l10 := t4;
        l11 := t5;
        l12 := t6;
        t23 := Int64($0000000000000002);
        t29 := Subtract_f64(t5, t3);
        t30 := l7;
        t31 := Multiply_f64(t29, t30);
        t32 := Add_f64(t3, t31);
        t36 := Subtract_f64(t6, t4);
        t37 := l7;
        t38 := Multiply_f64(t36, t37);
        t39 := Add_f64(t4, t38);
        t40 := Int64($0000000000000000);
        t41 := Int64($0000000000000000);
        r0 := t23;
        r1 := t40;
        r2 := t41;
        r3 := t3;
        r4 := t4;
        r5 := t32;
        r6 := t39;
        Leave_call;
        Exit;
      end else begin
        t60 := Int64($0000000000000003);
        if Equal_integer(t0, t60) then begin
          l13 := t1;
          l14 := t2;
          t42 := Int64($0000000000000003);
          t45 := Int64($0000000000000000);
          t46 := Concat_string(t2, t45, 'kava: out of memory'#10, 1);
          t47 := Int64($0000000000000000);
          t48 := Int64($0000000000000000);
          t49 := Int64($0000000000000000);
          t50 := Int64($0000000000000000);
          r0 := t42;
          r1 := t1;
          r2 := t46;
          r3 := t47;
          r4 := t48;
          r5 := t49;
          r6 := t50;
          Leave_call;
          Exit;
        end else begin
          l15 := t1;
          t51 := Int64($0000000000000004);
          t53 := Int64($0000000000000001);
          t54 := Concat_string(t1, t53, 'kava: out of memory'#10, 1);
          t55 := Int64($0000000000000000);
          t56 := Int64($0000000000000000);
          t57 := Int64($0000000000000000);
          t58 := Int64($0000000000000000);
          t59 := Int64($0000000000000000);
          r0 := t51;
          r1 := t54;
          r2 := t55;
          r3 := t56;
          r4 := t57;
          r5 := t58;
          r6 := t59;
          Leave_call;
          Exit;
        end;
      end;
    end;
  end;
end;

function f2(a0: Int64; a1: Int64; a2: Int64; a3: Int64; a4: Int64; a5: Int64; a6: Int64): Int64;
var
  l0: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  t2 := Length(a0);
  l10 := t2;
  while True do begin
    t3 := l1;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    t7 := Index(a1, t5, 'kava: index out of bounds'#10, 1);
    t8 := Index(a2, t5, 'kava: index out of bounds'#10, 1);
    t9 := Index(a3, t5, 'kava: index out of bounds'#10, 1);
    t10 := Index(a4, t5, 'kava: index out of bounds'#10, 1);
    t11 := Index(a5, t5, 'kava: index out of bounds'#10, 1);
    t12 := Index(a6, t5, 'kava: index out of bounds'#10, 1);
    t46 := Int64($0000000000000000);
    if Equal_integer(t6, t46) then begin
      t13 := l1;
      t14 := Int64($0000000000000001);
      t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
      l1 := t15;
      Continue;
    end else begin
      t45 := Int64($0000000000000001);
      if Equal_integer(t6, t45) then begin
        l2 := t9;
        t16 := l0;
        t18 := Add_f64(t16, t9);
        l0 := t18;
      end else begin
        t44 := Int64($0000000000000002);
        if Equal_integer(t6, t44) then begin
          l3 := t9;
          l4 := t10;
          l5 := t11;
          l6 := t12;
          t19 := l0;
          t22 := Subtract_f64(t11, t9);
          t23 := Add_f64(t19, t22);
          t26 := Subtract_f64(t12, t10);
          t27 := Add_f64(t23, t26);
          l0 := t27;
        end else begin
          t43 := Int64($0000000000000003);
          if Equal_integer(t6, t43) then begin
            l7 := t7;
            l8 := t8;
            t28 := l0;
            t30 := To_f64_unsigned(t7);
            t31 := Add_f64(t28, t30);
            t33 := String_length(t8);
            t34 := To_f64_signed(t33);
            t35 := Add_f64(t31, t34);
            l0 := t35;
            t37 := Int64($0000000000000063);
            if Equal_integer(t7, t37) then begin
              Break;
            end else begin
            end;
          end else begin
            l9 := t7;
            t38 := l0;
            t40 := String_length(t7);
            t41 := To_f64_signed(t40);
            t42 := Add_f64(t38, t41);
            l0 := t42;
          end;
        end;
      end;
    end;
    t47 := l1;
    t48 := Int64($0000000000000001);
    t49 := Add_i64(t47, t48, 'kava: i64 overflow'#10, 1);
    l1 := t49;
  end;
  t50 := l0;
  Leave_call;
  Result := t50;
  Exit;
end;

function f3(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64; l9: Int64; l10: Int64; l11: Int64; l12: Int64; l13: Int64; l14: Int64; l15: Int64; l16: Int64; l17: Int64; l18: Int64; l19: Int64; l20: Int64; l21: Int64; l22: Int64; l23: Int64; l24: Int64; l25: Int64; l26: Int64; l27: Int64; l28: Int64; l29: Int64; l30: Int64; l31: Int64): Int64;
var
  l32: Int64;
  l33: Int64;
  l34: Int64;
  l35: Int64;
  l36: Int64;
  l37: Int64;
  l38: Int64;
  l39: Int64;
  l40: Int64;
  l41: Int64;
  l42: Int64;
  l43: Int64;
  l44: Int64;
  l45: Int64;
  l46: Int64;
  l47: Int64;
  l48: Int64;
  l49: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := l4;
  t5 := l5;
  t6 := l6;
  t7 := l7;
  t8 := l8;
  t9 := l9;
  t10 := l10;
  t11 := l11;
  t12 := l12;
  t13 := l13;
  t14 := l14;
  t15 := l15;
  t16 := l16;
  t17 := l17;
  t18 := l18;
  t19 := l19;
  t20 := l20;
  t21 := l21;
  t22 := l22;
  t23 := l23;
  t24 := l24;
  t25 := l25;
  t26 := l26;
  t27 := l27;
  t28 := l28;
  t29 := l29;
  t30 := l30;
  t31 := l31;
  t32 := Int64($0000000000000000);
  l32 := t32;
  if Equal_integer(t0, t16) then begin
    t33 := Int64($0000000000000001);
    l32 := t33;
    t34 := Int64($0000000000000001);
    if Equal_integer(t0, t34) then begin
      if Equal_integer(t7, t23) then begin
        t35 := Int64($0000000000000001);
        t37 := t35;
      end else begin
        t36 := Int64($0000000000000000);
        t37 := t36;
      end;
      l33 := t37;
      t39 := Int64($0000000000000000);
      if Not_equal_integer(t37, t39) then begin
        t40 := Int64($0000000000000000);
        l34 := t40;
        if Equal_integer(t1, t17) then begin
          t41 := Int64($0000000000000001);
          l34 := t41;
          t42 := Int64($0000000000000001);
          if Equal_integer(t1, t42) then begin
            if Equal_f64(t8, t24) then begin
              t43 := Int64($0000000000000001);
              t45 := t43;
            end else begin
              t44 := Int64($0000000000000000);
              t45 := t44;
            end;
            l34 := t45;
          end else begin
          end;
          t46 := Int64($0000000000000002);
          if Equal_integer(t1, t46) then begin
            if Equal_f64(t8, t24) then begin
              t47 := Int64($0000000000000001);
              t49 := t47;
            end else begin
              t48 := Int64($0000000000000000);
              t49 := t48;
            end;
            l36 := t49;
            t51 := Int64($0000000000000000);
            if Not_equal_integer(t49, t51) then begin
              if Equal_f64(t9, t25) then begin
                t52 := Int64($0000000000000001);
                t54 := t52;
              end else begin
                t53 := Int64($0000000000000000);
                t54 := t53;
              end;
              l36 := t54;
            end else begin
            end;
            t55 := l36;
            l35 := t55;
            t57 := Int64($0000000000000000);
            if Not_equal_integer(t55, t57) then begin
              if Equal_f64(t10, t26) then begin
                t58 := Int64($0000000000000001);
                t60 := t58;
              end else begin
                t59 := Int64($0000000000000000);
                t60 := t59;
              end;
              l37 := t60;
              t62 := Int64($0000000000000000);
              if Not_equal_integer(t60, t62) then begin
                if Equal_f64(t11, t27) then begin
                  t63 := Int64($0000000000000001);
                  t65 := t63;
                end else begin
                  t64 := Int64($0000000000000000);
                  t65 := t64;
                end;
                l37 := t65;
              end else begin
              end;
              t66 := l37;
              l35 := t66;
            end else begin
            end;
            t67 := l35;
            l34 := t67;
          end else begin
          end;
          t68 := Int64($0000000000000003);
          if Equal_integer(t1, t68) then begin
            if Equal_integer(t3, t19) then begin
              t69 := Int64($0000000000000001);
              t71 := t69;
            end else begin
              t70 := Int64($0000000000000000);
              t71 := t70;
            end;
            l38 := t71;
            t73 := Int64($0000000000000000);
            if Not_equal_integer(t71, t73) then begin
              if Equal_string(t4, t20) then begin
                t74 := Int64($0000000000000001);
                t76 := t74;
              end else begin
                t75 := Int64($0000000000000000);
                t76 := t75;
              end;
              l38 := t76;
            end else begin
            end;
            t77 := l38;
            l34 := t77;
          end else begin
          end;
          t78 := Int64($0000000000000004);
          if Equal_integer(t1, t78) then begin
            if Equal_string(t3, t19) then begin
              t79 := Int64($0000000000000001);
              t81 := t79;
            end else begin
              t80 := Int64($0000000000000000);
              t81 := t80;
            end;
            l34 := t81;
          end else begin
          end;
        end else begin
        end;
        t82 := l34;
        l33 := t82;
      end else begin
      end;
      t83 := l33;
      l32 := t83;
    end else begin
    end;
    t84 := Int64($0000000000000002);
    if Equal_integer(t0, t84) then begin
      t85 := Int64($0000000000000000);
      l40 := t85;
      if Equal_integer(t1, t17) then begin
        t86 := Int64($0000000000000001);
        l40 := t86;
        t87 := Int64($0000000000000001);
        if Equal_integer(t1, t87) then begin
          if Equal_f64(t8, t24) then begin
            t88 := Int64($0000000000000001);
            t90 := t88;
          end else begin
            t89 := Int64($0000000000000000);
            t90 := t89;
          end;
          l40 := t90;
        end else begin
        end;
        t91 := Int64($0000000000000002);
        if Equal_integer(t1, t91) then begin
          if Equal_f64(t8, t24) then begin
            t92 := Int64($0000000000000001);
            t94 := t92;
          end else begin
            t93 := Int64($0000000000000000);
            t94 := t93;
          end;
          l42 := t94;
          t96 := Int64($0000000000000000);
          if Not_equal_integer(t94, t96) then begin
            if Equal_f64(t9, t25) then begin
              t97 := Int64($0000000000000001);
              t99 := t97;
            end else begin
              t98 := Int64($0000000000000000);
              t99 := t98;
            end;
            l42 := t99;
          end else begin
          end;
          t100 := l42;
          l41 := t100;
          t102 := Int64($0000000000000000);
          if Not_equal_integer(t100, t102) then begin
            if Equal_f64(t10, t26) then begin
              t103 := Int64($0000000000000001);
              t105 := t103;
            end else begin
              t104 := Int64($0000000000000000);
              t105 := t104;
            end;
            l43 := t105;
            t107 := Int64($0000000000000000);
            if Not_equal_integer(t105, t107) then begin
              if Equal_f64(t11, t27) then begin
                t108 := Int64($0000000000000001);
                t110 := t108;
              end else begin
                t109 := Int64($0000000000000000);
                t110 := t109;
              end;
              l43 := t110;
            end else begin
            end;
            t111 := l43;
            l41 := t111;
          end else begin
          end;
          t112 := l41;
          l40 := t112;
        end else begin
        end;
        t113 := Int64($0000000000000003);
        if Equal_integer(t1, t113) then begin
          if Equal_integer(t3, t19) then begin
            t114 := Int64($0000000000000001);
            t116 := t114;
          end else begin
            t115 := Int64($0000000000000000);
            t116 := t115;
          end;
          l44 := t116;
          t118 := Int64($0000000000000000);
          if Not_equal_integer(t116, t118) then begin
            if Equal_string(t4, t20) then begin
              t119 := Int64($0000000000000001);
              t121 := t119;
            end else begin
              t120 := Int64($0000000000000000);
              t121 := t120;
            end;
            l44 := t121;
          end else begin
          end;
          t122 := l44;
          l40 := t122;
        end else begin
        end;
        t123 := Int64($0000000000000004);
        if Equal_integer(t1, t123) then begin
          if Equal_string(t3, t19) then begin
            t124 := Int64($0000000000000001);
            t126 := t124;
          end else begin
            t125 := Int64($0000000000000000);
            t126 := t125;
          end;
          l40 := t126;
        end else begin
        end;
      end else begin
      end;
      t127 := l40;
      l39 := t127;
      t129 := Int64($0000000000000000);
      if Not_equal_integer(t127, t129) then begin
        t130 := Int64($0000000000000000);
        l45 := t130;
        if Equal_integer(t2, t18) then begin
          t131 := Int64($0000000000000001);
          l45 := t131;
          t132 := Int64($0000000000000001);
          if Equal_integer(t2, t132) then begin
            if Equal_f64(t12, t28) then begin
              t133 := Int64($0000000000000001);
              t135 := t133;
            end else begin
              t134 := Int64($0000000000000000);
              t135 := t134;
            end;
            l45 := t135;
          end else begin
          end;
          t136 := Int64($0000000000000002);
          if Equal_integer(t2, t136) then begin
            if Equal_f64(t12, t28) then begin
              t137 := Int64($0000000000000001);
              t139 := t137;
            end else begin
              t138 := Int64($0000000000000000);
              t139 := t138;
            end;
            l47 := t139;
            t141 := Int64($0000000000000000);
            if Not_equal_integer(t139, t141) then begin
              if Equal_f64(t13, t29) then begin
                t142 := Int64($0000000000000001);
                t144 := t142;
              end else begin
                t143 := Int64($0000000000000000);
                t144 := t143;
              end;
              l47 := t144;
            end else begin
            end;
            t145 := l47;
            l46 := t145;
            t147 := Int64($0000000000000000);
            if Not_equal_integer(t145, t147) then begin
              if Equal_f64(t14, t30) then begin
                t148 := Int64($0000000000000001);
                t150 := t148;
              end else begin
                t149 := Int64($0000000000000000);
                t150 := t149;
              end;
              l48 := t150;
              t152 := Int64($0000000000000000);
              if Not_equal_integer(t150, t152) then begin
                if Equal_f64(t15, t31) then begin
                  t153 := Int64($0000000000000001);
                  t155 := t153;
                end else begin
                  t154 := Int64($0000000000000000);
                  t155 := t154;
                end;
                l48 := t155;
              end else begin
              end;
              t156 := l48;
              l46 := t156;
            end else begin
            end;
            t157 := l46;
            l45 := t157;
          end else begin
          end;
          t158 := Int64($0000000000000003);
          if Equal_integer(t2, t158) then begin
            if Equal_integer(t5, t21) then begin
              t159 := Int64($0000000000000001);
              t161 := t159;
            end else begin
              t160 := Int64($0000000000000000);
              t161 := t160;
            end;
            l49 := t161;
            t163 := Int64($0000000000000000);
            if Not_equal_integer(t161, t163) then begin
              if Equal_string(t6, t22) then begin
                t164 := Int64($0000000000000001);
                t166 := t164;
              end else begin
                t165 := Int64($0000000000000000);
                t166 := t165;
              end;
              l49 := t166;
            end else begin
            end;
            t167 := l49;
            l45 := t167;
          end else begin
          end;
          t168 := Int64($0000000000000004);
          if Equal_integer(t2, t168) then begin
            if Equal_string(t5, t21) then begin
              t169 := Int64($0000000000000001);
              t171 := t169;
            end else begin
              t170 := Int64($0000000000000000);
              t171 := t170;
            end;
            l45 := t171;
          end else begin
          end;
        end else begin
        end;
        t172 := l45;
        l39 := t172;
      end else begin
      end;
      t173 := l39;
      l32 := t173;
    end else begin
    end;
  end else begin
  end;
  t174 := l32;
  Leave_call;
  Result := t174;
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
  t195: Int64;
  t196: Int64;
  t197: Int64;
  t198: Int64;
  t199: Int64;
  t200: Int64;
  t201: Int64;
  t202: Int64;
  t203: Int64;
  t204: Int64;
  t205: Int64;
  t206: Int64;
  t207: Int64;
  t208: Int64;
  t209: Int64;
  t210: Int64;
  t211: Int64;
  t212: Int64;
  t213: Int64;
  t214: Int64;
  t215: Int64;
  t216: Int64;
  t217: Int64;
  t218: Int64;
  t219: Int64;
  t220: Int64;
  t221: Int64;
  t222: Int64;
  t223: Int64;
  t224: Int64;
  t225: Int64;
  t226: Int64;
  t227: Int64;
  t228: Int64;
  t229: Int64;
  t230: Int64;
  t231: Int64;
  t232: Int64;
  t233: Int64;
  t234: Int64;
  t235: Int64;
  t236: Int64;
  t237: Int64;
  t238: Int64;
  t239: Int64;
  t240: Int64;
  t241: Int64;
  t242: Int64;
  t243: Int64;
  t244: Int64;
  t245: Int64;
  t246: Int64;
  t247: Int64;
  t248: Int64;
  t249: Int64;
  t250: Int64;
  t251: Int64;
  t252: Int64;
  t253: Int64;
  t254: Int64;
  t255: Int64;
  t256: Int64;
  t257: Int64;
  t258: Int64;
  t259: Int64;
  t260: Int64;
  t261: Int64;
  t262: Int64;
  t263: Int64;
  t264: Int64;
  t265: Int64;
  t266: Int64;
  t267: Int64;
  t268: Int64;
  t269: Int64;
  t270: Int64;
  t271: Int64;
  t272: Int64;
  t273: Int64;
  t274: Int64;
  t275: Int64;
  t276: Int64;
  t277: Int64;
  t278: Int64;
  t279: Int64;
  t280: Int64;
  t281: Int64;
  t282: Int64;
  t283: Int64;
  t284: Int64;
  t285: Int64;
  t286: Int64;
  t287: Int64;
  t288: Int64;
  t289: Int64;
  t290: Int64;
  t291: Int64;
  t292: Int64;
  t293: Int64;
  t294: Int64;
  t295: Int64;
  t296: Int64;
  t297: Int64;
  t298: Int64;
  t299: Int64;
  t300: Int64;
  t301: Int64;
  t302: Int64;
  t303: Int64;
  t304: Int64;
  t305: Int64;
  t306: Int64;
  t307: Int64;
  t308: Int64;
  t309: Int64;
  t310: Int64;
  t311: Int64;
  t312: Int64;
  t313: Int64;
  t314: Int64;
  t315: Int64;
  t316: Int64;
  t317: Int64;
  t318: Int64;
  t319: Int64;
  t320: Int64;
  t321: Int64;
  t322: Int64;
  t323: Int64;
  t324: Int64;
  t325: Int64;
  t326: Int64;
  t327: Int64;
  t328: Int64;
  t329: Int64;
  t330: Int64;
  t331: Int64;
  t332: Int64;
  t333: Int64;
  t334: Int64;
  t335: Int64;
  t336: Int64;
  t337: Int64;
  t338: Int64;
  t339: Int64;
  t340: Int64;
  t341: Int64;
  t342: Int64;
begin
  Size_array_table(14, 67108864);
  Size_f64_limbs(200);
  Size_string_table(23);
  Set_string_lit(0, '!');
  Set_string_lit(1, '_scaled');
  Set_string_lit(2, 'ab');
  Set_string_lit(3, 'c');
  Set_string_lit(4, 'hello');
  Set_string_lit(5, 'eq_unit_ok');
  Set_string_lit(6, 'abc');
  Set_string_lit(7, 'abd');
  Set_string_lit(8, 'eq_shared_u64_string_ok');
  Set_string_lit(9, 'world');
  Set_string_lit(10, 'he');
  Set_string_lit(11, 'llo');
  Set_string_lit(12, 'eq_string_payload_ok');
  Set_string_lit(13, 'eq_nan_ok');
  Set_string_lit(14, 'eq_record_with_enum_ok');
  Set_string_lit(15, 'eq_nested_enum_ok');
  Set_string_lit(16, 'bad');
  Set_string_lit(17, 'one');
  Set_string_lit(18, 'o');
  Set_string_lit(19, 'ne');
  Set_string_lit(20, 'two');
  Set_string_lit(21, 'stop');
  Set_string_lit(22, 'xyz');
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000000);
  t5 := Int64($0000000000000000);
  t6 := Int64($0000000000000000);
  t7 := f0(t0, t1, t2, t3, t4, t5, t6);
  Print_f64_newline(t7);
  t8 := Int64($0000000000000001);
  t9 := Int64($0000000000000000);
  t10 := Int64($0000000000000000);
  t11 := Int64($4008000000000000);
  t12 := Int64($0000000000000000);
  t13 := Int64($0000000000000000);
  t14 := Int64($0000000000000000);
  t15 := f0(t8, t9, t10, t11, t12, t13, t14);
  Print_f64_newline(t15);
  t16 := Int64($0000000000000002);
  t17 := Int64($0000000000000000);
  t18 := Int64($0000000000000000);
  t19 := Int64($3FF0000000000000);
  t20 := Int64($4000000000000000);
  t21 := Int64($4010000000000000);
  t22 := Int64($4018000000000000);
  t23 := f0(t16, t17, t18, t19, t20, t21, t22);
  Print_f64_newline(t23);
  t24 := Int64($0000000000000003);
  t25 := Int64($0000000000000007);
  t26 := Int64($0000000000000006);
  t27 := Int64($0000000000000000);
  t28 := Int64($0000000000000000);
  t29 := Int64($0000000000000000);
  t30 := Int64($0000000000000000);
  t31 := f0(t24, t25, t26, t27, t28, t29, t30);
  Print_f64_newline(t31);
  t32 := Int64($0000000000000004);
  t33 := Int64($0000000000000004);
  t34 := Int64($0000000000000000);
  t35 := Int64($0000000000000000);
  t36 := Int64($0000000000000000);
  t37 := Int64($0000000000000000);
  t38 := Int64($0000000000000000);
  t39 := f0(t32, t33, t34, t35, t36, t37, t38);
  Print_f64_newline(t39);
  t40 := Int64($0000000000000002);
  t41 := Int64($0000000000000000);
  t42 := Int64($0000000000000000);
  t43 := Int64($3FF0000000000000);
  t44 := Int64($4000000000000000);
  t45 := Int64($4010000000000000);
  t46 := Int64($4018000000000000);
  t47 := Int64($4000000000000000);
  f1(t40, t41, t42, t43, t44, t45, t46, t47, t48, t49, t50, t51, t52, t53, t54);
  g0 := t48;
  g1 := t49;
  g2 := t50;
  g3 := t51;
  g4 := t52;
  g5 := t53;
  g6 := t54;
  t62 := f0(t48, t49, t50, t51, t52, t53, t54);
  Print_f64_newline(t62);
  t63 := Int64($0000000000000005);
  Print_string_newline(t63);
  t64 := Int64($0000000000000006);
  t65 := Int64($0000000000000006);
  t66 := Int64($0000000000000000);
  g10 := t66;
  t67 := Int64($0000000000000001);
  g10 := t67;
  t68 := Int64($0000000000000001);
  g11 := t68;
  if Equal_string(t64, t65) then begin
    t69 := Int64($0000000000000001);
    t71 := t69;
  end else begin
    t70 := Int64($0000000000000000);
    t71 := t70;
  end;
  g11 := t71;
  g10 := t71;
  g9 := t71;
  t75 := Int64($0000000000000000);
  if Not_equal_integer(t71, t75) then begin
    t76 := Int64($0000000000000006);
    t77 := Int64($0000000000000007);
    t78 := Int64($0000000000000001);
    g12 := t78;
    t79 := Int64($0000000000000000);
    g12 := t79;
    t80 := Int64($0000000000000000);
    g13 := t80;
    if Not_equal_string(t76, t77) then begin
      t81 := Int64($0000000000000001);
      t83 := t81;
    end else begin
      t82 := Int64($0000000000000000);
      t83 := t82;
    end;
    g13 := t83;
    g12 := t83;
    g9 := t83;
  end else begin
  end;
  t86 := g9;
  t87 := Int64($0000000000000000);
  if Not_equal_integer(t86, t87) then begin
    t88 := Int64($0000000000000001);
    g9 := t88;
  end else begin
  end;
  t89 := g9;
  t90 := Int64($0000000000000000);
  if Not_equal_integer(t89, t90) then begin
    t91 := Int64($0000000000000008);
    Print_string_newline(t91);
  end else begin
  end;
  t92 := Int64($0000000000000004);
  t93 := Int64($0000000000000009);
  t94 := Int64($0000000000000001);
  g14 := t94;
  t95 := Int64($0000000000000000);
  g14 := t95;
  if Not_equal_string(t92, t93) then begin
    t96 := Int64($0000000000000001);
    t98 := t96;
  end else begin
    t97 := Int64($0000000000000000);
    t98 := t97;
  end;
  g14 := t98;
  t100 := Int64($0000000000000000);
  if Not_equal_integer(t98, t100) then begin
    t101 := Int64($0000000000000004);
    t102 := Int64($000000000000000A);
    t103 := Int64($000000000000000B);
    t104 := Concat_string(t102, t103, 'kava: out of memory'#10, 1);
    t105 := Int64($0000000000000000);
    g15 := t105;
    t106 := Int64($0000000000000001);
    g15 := t106;
    if Equal_string(t101, t104) then begin
      t107 := Int64($0000000000000001);
      t109 := t107;
    end else begin
      t108 := Int64($0000000000000000);
      t109 := t108;
    end;
    g15 := t109;
    t112 := t109;
  end else begin
    t111 := Int64($0000000000000000);
    t112 := t111;
  end;
  t113 := Int64($0000000000000000);
  if Not_equal_integer(t112, t113) then begin
    t114 := Int64($000000000000000C);
    Print_string_newline(t114);
  end else begin
  end;
  t115 := Int64($0000000000000000);
  t116 := Int64($0000000000000000);
  t117 := Divide_f64(t115, t116);
  g7 := t117;
  g8 := t117;
  t121 := Int64($0000000000000001);
  g16 := t121;
  t122 := Int64($0000000000000000);
  g16 := t122;
  if Not_equal_f64(t117, t117) then begin
    t123 := Int64($0000000000000001);
    t125 := t123;
  end else begin
    t124 := Int64($0000000000000000);
    t125 := t124;
  end;
  g16 := t125;
  t127 := Int64($0000000000000000);
  if Not_equal_integer(t125, t127) then begin
    t130 := Int64($0000000000000001);
    g17 := t130;
    t131 := Int64($0000000000000000);
    g17 := t131;
    if Not_equal_f64(t117, t117) then begin
      t132 := Int64($0000000000000001);
      t134 := t132;
    end else begin
      t133 := Int64($0000000000000000);
      t134 := t133;
    end;
    g17 := t134;
    t137 := t134;
  end else begin
    t136 := Int64($0000000000000000);
    t137 := t136;
  end;
  t138 := Int64($0000000000000000);
  if Not_equal_integer(t137, t138) then begin
    t139 := Int64($000000000000000D);
    Print_string_newline(t139);
  end else begin
  end;
  t140 := Int64($000000000000000E);
  Print_string_newline(t140);
  t141 := Int64($0000000000000001);
  g18 := t141;
  t142 := Int64($0000000000000001);
  t143 := Int64($0000000000000002);
  t144 := Int64($0000000000000000);
  t145 := Int64($0000000000000000);
  t146 := Int64($0000000000000000);
  t147 := Int64($0000000000000000);
  t148 := Int64($0000000000000000);
  t149 := Int64($000000000000000A);
  t150 := Int64($3FF0000000000000);
  t151 := Int64($4000000000000000);
  t152 := Int64($4010000000000000);
  t153 := Int64($4018000000000000);
  t154 := Int64($0000000000000000);
  t155 := Int64($0000000000000000);
  t156 := Int64($0000000000000000);
  t157 := Int64($0000000000000000);
  t158 := Int64($0000000000000002);
  t159 := Int64($0000000000000003);
  t160 := Int64($0000000000000004);
  t161 := Int64($0000000000000007);
  t162 := Int64($0000000000000006);
  t163 := Int64($0000000000000004);
  t164 := Int64($0000000000000000);
  t165 := Int64($0000000000000000);
  t166 := Int64($0000000000000000);
  t167 := Int64($0000000000000000);
  t168 := Int64($0000000000000000);
  t169 := Int64($0000000000000000);
  t170 := Int64($0000000000000000);
  t171 := Int64($0000000000000000);
  t172 := Int64($0000000000000000);
  t173 := Int64($0000000000000000);
  t174 := f3(t142, t143, t144, t145, t146, t147, t148, t149, t150, t151, t152, t153, t154, t155, t156, t157, t158, t159, t160, t161, t162, t163, t164, t165, t166, t167, t168, t169, t170, t171, t172, t173);
  t175 := Int64($0000000000000000);
  if Equal_integer(t174, t175) then begin
    t176 := Int64($0000000000000001);
    t178 := t176;
  end else begin
    t177 := Int64($0000000000000000);
    t178 := t177;
  end;
  g18 := t178;
  t180 := Int64($0000000000000000);
  if Not_equal_integer(t178, t180) then begin
    t181 := Int64($0000000000000002);
    t182 := Int64($0000000000000003);
    t183 := Int64($0000000000000004);
    t184 := Int64($0000000000000007);
    t185 := Int64($0000000000000006);
    t186 := Int64($0000000000000004);
    t187 := Int64($0000000000000000);
    t188 := Int64($0000000000000000);
    t189 := Int64($0000000000000000);
    t190 := Int64($0000000000000000);
    t191 := Int64($0000000000000000);
    t192 := Int64($0000000000000000);
    t193 := Int64($0000000000000000);
    t194 := Int64($0000000000000000);
    t195 := Int64($0000000000000000);
    t196 := Int64($0000000000000000);
    t197 := Int64($0000000000000002);
    t198 := Int64($0000000000000003);
    t199 := Int64($0000000000000007);
    t200 := Int64($0000000000000006);
    t201 := Int64($0000000000000000);
    t202 := Int64($0000000000000000);
    t203 := Int64($0000000000000000);
    t204 := Int64($0000000000000000);
    t205 := Int64($0000000000000004);
    t206 := Int64($0000000000000004);
    t207 := Int64($0000000000000000);
    t208 := Int64($0000000000000000);
    t209 := Int64($0000000000000000);
    t210 := Int64($0000000000000000);
    t211 := Int64($0000000000000000);
    t212 := Int64($0000000000000000);
    t213 := f3(t181, t182, t183, t184, t185, t186, t187, t188, t189, t190, t191, t192, t193, t194, t195, t196, t197, t198, t205, t199, t200, t206, t207, t212, t201, t202, t203, t204, t208, t209, t210, t211);
    g18 := t213;
  end else begin
  end;
  t214 := g18;
  t215 := Int64($0000000000000000);
  if Not_equal_integer(t214, t215) then begin
    t216 := Int64($000000000000000F);
    Print_string_newline(t216);
  end else begin
  end;
  t217 := Int64($000000000000000A);
  Print_signed_newline(t217);
  t218 := Int64($0000000000000002);
  t219 := Int64($0000000000000000);
  t220 := Int64($0000000000000000);
  t221 := Int64($3FF0000000000000);
  t222 := Int64($4000000000000000);
  t223 := Int64($4010000000000000);
  t224 := Int64($4018000000000000);
  t225 := f0(t218, t219, t220, t221, t222, t223, t224);
  Print_f64_newline(t225);
  t226 := Int64($0000000000000011);
  t227 := Int64($0000000000000012);
  t228 := Int64($0000000000000013);
  t229 := Concat_string(t227, t228, 'kava: out of memory'#10, 1);
  t230 := Int64($0000000000000000);
  g19 := t230;
  t231 := Int64($0000000000000001);
  g19 := t231;
  t232 := Int64($0000000000000001);
  g20 := t232;
  if Equal_string(t226, t229) then begin
    t233 := Int64($0000000000000001);
    t235 := t233;
  end else begin
    t234 := Int64($0000000000000000);
    t235 := t234;
  end;
  g20 := t235;
  g19 := t235;
  t238 := Int64($0000000000000000);
  if Not_equal_integer(t235, t238) then begin
    t239 := Int64($0000000000000011);
    t240 := Int64($0000000000000014);
    t241 := Int64($0000000000000001);
    g21 := t241;
    t242 := Int64($0000000000000000);
    g21 := t242;
    t243 := Int64($0000000000000000);
    g22 := t243;
    if Not_equal_string(t239, t240) then begin
      t244 := Int64($0000000000000001);
      t246 := t244;
    end else begin
      t245 := Int64($0000000000000000);
      t246 := t245;
    end;
    g22 := t246;
    g21 := t246;
    t250 := t246;
  end else begin
    t249 := Int64($0000000000000000);
    t250 := t249;
  end;
  t251 := Int64($0000000000000000);
  if Not_equal_integer(t250, t251) then begin
    t252 := Int64($000000000000002A);
    Print_signed_newline(t252);
    t253 := Int64($0000000000000011);
    Print_string_newline(t253);
  end else begin
  end;
  t254 := Int64($0000000000000000);
  t255 := Int64($0000000000000000);
  t256 := Int64($0000000000000000);
  t257 := Int64($0000000000000000);
  t258 := Int64($0000000000000000);
  t259 := Int64($0000000000000000);
  t260 := Int64($0000000000000000);
  t261 := Int64($0000000000000001);
  t262 := Int64($4004000000000000);
  t263 := Int64($0000000000000000);
  t264 := Int64($0000000000000000);
  t265 := Int64($0000000000000000);
  t266 := Int64($0000000000000000);
  t267 := Int64($0000000000000000);
  Make_array(0, 1, [t254, t261], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [t255, t263], 'kava: out of memory'#10, 1);
  Make_array(2, 8, [t256, t264], 'kava: out of memory'#10, 1);
  Make_array(3, 8, [t257, t262], 'kava: out of memory'#10, 1);
  Make_array(4, 8, [t258, t265], 'kava: out of memory'#10, 1);
  Make_array(5, 8, [t259, t266], 'kava: out of memory'#10, 1);
  Make_array(6, 8, [t260, t267], 'kava: out of memory'#10, 1);
  t268 := Int64($0000000000000002);
  t269 := Int64($3FF0000000000000);
  t270 := Int64($4000000000000000);
  t271 := Int64($4010000000000000);
  t272 := Int64($4018000000000000);
  t273 := Int64($0000000000000000);
  t274 := Int64($0000000000000000);
  Push(Int64($0000000000000000), 1, t268, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000001), 8, t273, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000002), 8, t274, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000003), 8, t269, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000004), 8, t270, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000005), 8, t271, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000006), 8, t272, 'kava: out of memory'#10, 1);
  t275 := Int64($0000000000000003);
  t276 := Int64($0000000000000063);
  t277 := Int64($0000000000000015);
  t278 := Int64($0000000000000000);
  t279 := Int64($0000000000000000);
  t280 := Int64($0000000000000000);
  t281 := Int64($0000000000000000);
  Push(Int64($0000000000000000), 1, t275, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000001), 8, t276, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000002), 8, t277, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000003), 8, t278, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000004), 8, t279, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000005), 8, t280, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000006), 8, t281, 'kava: out of memory'#10, 1);
  t282 := Int64($0000000000000001);
  t283 := Int64($408F400000000000);
  t284 := Int64($0000000000000000);
  t285 := Int64($0000000000000000);
  t286 := Int64($0000000000000000);
  t287 := Int64($0000000000000000);
  t288 := Int64($0000000000000000);
  Push(Int64($0000000000000000), 1, t282, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000001), 8, t284, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000002), 8, t285, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000003), 8, t283, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000004), 8, t286, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000005), 8, t287, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000006), 8, t288, 'kava: out of memory'#10, 1);
  t289 := Int64($0000000000000000);
  t290 := Int64($0000000000000001);
  t291 := Int64($0000000000000002);
  t292 := Int64($0000000000000003);
  t293 := Int64($0000000000000004);
  t294 := Int64($0000000000000005);
  t295 := Int64($0000000000000006);
  t296 := f2(t289, t290, t291, t292, t293, t294, t295);
  Print_f64_newline(t296);
  t297 := Int64($0000000000000001);
  t298 := Int64($0000000000000004);
  t299 := Int64($0000000000000016);
  t300 := Int64($0000000000000000);
  t301 := Int64($0000000000000000);
  t302 := Int64($0000000000000000);
  t303 := Int64($0000000000000000);
  t304 := Int64($0000000000000000);
  Assign_index(Int64($0000000000000000), t297, t298, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000001), t297, t299, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000002), t297, t300, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000003), t297, t301, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000004), t297, t302, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000005), t297, t303, 'kava: index out of bounds'#10, 1);
  Assign_index(Int64($0000000000000006), t297, t304, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000000), 1, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000001), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000002), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000003), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000004), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000005), 8, 'kava: index out of bounds'#10, 1);
  Pop(Int64($0000000000000006), 8, 'kava: index out of bounds'#10, 1);
  t305 := Int64($0000000000000001);
  t306 := Int64($4024000000000000);
  t307 := Int64($0000000000000000);
  t308 := Int64($0000000000000000);
  t309 := Int64($0000000000000000);
  t310 := Int64($0000000000000000);
  t311 := Int64($0000000000000000);
  Make_array(7, 1, [t305], 'kava: out of memory'#10, 1);
  Make_array(8, 8, [t307], 'kava: out of memory'#10, 1);
  Make_array(9, 8, [t308], 'kava: out of memory'#10, 1);
  Make_array(10, 8, [t306], 'kava: out of memory'#10, 1);
  Make_array(11, 8, [t309], 'kava: out of memory'#10, 1);
  Make_array(12, 8, [t310], 'kava: out of memory'#10, 1);
  Make_array(13, 8, [t311], 'kava: out of memory'#10, 1);
  t312 := Int64($0000000000000000);
  t313 := Int64($0000000000000001);
  t314 := Int64($0000000000000002);
  t315 := Int64($0000000000000003);
  t316 := Int64($0000000000000004);
  t317 := Int64($0000000000000005);
  t318 := Int64($0000000000000006);
  g23 := t312;
  g24 := t313;
  g25 := t314;
  g26 := t315;
  g27 := t316;
  g28 := t317;
  g29 := t318;
  t326 := f2(t312, t313, t314, t315, t316, t317, t318);
  Print_f64_newline(t326);
  t327 := Int64($0000000000000007);
  t328 := Int64($0000000000000008);
  t329 := Int64($0000000000000009);
  t330 := Int64($000000000000000A);
  t331 := Int64($000000000000000B);
  t332 := Int64($000000000000000C);
  t333 := Int64($000000000000000D);
  g30 := t327;
  g31 := t328;
  g32 := t329;
  g33 := t330;
  g34 := t331;
  g35 := t332;
  g36 := t333;
  t341 := f2(t327, t328, t329, t330, t331, t332, t333);
  Print_f64_newline(t341);
  Clear(Int64($0000000000000000), 1);
  Clear(Int64($0000000000000001), 8);
  Clear(Int64($0000000000000002), 8);
  Clear(Int64($0000000000000003), 8);
  Clear(Int64($0000000000000004), 8);
  Clear(Int64($0000000000000005), 8);
  Clear(Int64($0000000000000006), 8);
  t342 := Length(Int64($0000000000000000));
  Print_signed_newline(t342);
end.
