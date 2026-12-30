program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
begin
  Size_array_table(0);
  Size_f64_limbs(200);
  t0 := Int64($3FF0000000000000);
  g0 := t0;
  t1 := Int64($4000000000000000);
  g1 := t1;
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000000);
  t4 := Divide_f64(t2, t3);
  g2 := t4;
  t5 := Int64($0000000000000001);
  g3 := t5;
  t6 := Int64($0000000000000000);
  g4 := t6;
  t7 := g0;
  t8 := g1;
  if Less_f64(t7, t8) then begin
    t9 := g3;
    t11 := t9;
  end else begin
    t10 := g4;
    t11 := t10;
  end;
  Print_signed_newline(t11);
  t12 := g0;
  t13 := g1;
  if Less_equal_f64(t12, t13) then begin
    t14 := g3;
    t16 := t14;
  end else begin
    t15 := g4;
    t16 := t15;
  end;
  Print_signed_newline(t16);
  t17 := g0;
  t18 := g1;
  if Greater_f64(t17, t18) then begin
    t19 := g3;
    t21 := t19;
  end else begin
    t20 := g4;
    t21 := t20;
  end;
  Print_signed_newline(t21);
  t22 := g0;
  t23 := g1;
  if Greater_equal_f64(t22, t23) then begin
    t24 := g3;
    t26 := t24;
  end else begin
    t25 := g4;
    t26 := t25;
  end;
  Print_signed_newline(t26);
  t27 := g0;
  t28 := g1;
  if Equal_f64(t27, t28) then begin
    t29 := g3;
    t31 := t29;
  end else begin
    t30 := g4;
    t31 := t30;
  end;
  Print_signed_newline(t31);
  t32 := g0;
  t33 := g1;
  if Not_equal_f64(t32, t33) then begin
    t34 := g3;
    t36 := t34;
  end else begin
    t35 := g4;
    t36 := t35;
  end;
  Print_signed_newline(t36);
  t37 := g0;
  t38 := g0;
  if Less_equal_f64(t37, t38) then begin
    t39 := g3;
    t41 := t39;
  end else begin
    t40 := g4;
    t41 := t40;
  end;
  Print_signed_newline(t41);
  t42 := g0;
  t43 := g0;
  if Greater_equal_f64(t42, t43) then begin
    t44 := g3;
    t46 := t44;
  end else begin
    t45 := g4;
    t46 := t45;
  end;
  Print_signed_newline(t46);
  t47 := g0;
  t48 := g0;
  if Equal_f64(t47, t48) then begin
    t49 := g3;
    t51 := t49;
  end else begin
    t50 := g4;
    t51 := t50;
  end;
  Print_signed_newline(t51);
  t52 := g2;
  t53 := g0;
  if Less_f64(t52, t53) then begin
    t54 := g3;
    t56 := t54;
  end else begin
    t55 := g4;
    t56 := t55;
  end;
  Print_signed_newline(t56);
  t57 := g2;
  t58 := g0;
  if Less_equal_f64(t57, t58) then begin
    t59 := g3;
    t61 := t59;
  end else begin
    t60 := g4;
    t61 := t60;
  end;
  Print_signed_newline(t61);
  t62 := g2;
  t63 := g0;
  if Greater_f64(t62, t63) then begin
    t64 := g3;
    t66 := t64;
  end else begin
    t65 := g4;
    t66 := t65;
  end;
  Print_signed_newline(t66);
  t67 := g2;
  t68 := g0;
  if Greater_equal_f64(t67, t68) then begin
    t69 := g3;
    t71 := t69;
  end else begin
    t70 := g4;
    t71 := t70;
  end;
  Print_signed_newline(t71);
  t72 := g2;
  t73 := g2;
  if Equal_f64(t72, t73) then begin
    t74 := g3;
    t76 := t74;
  end else begin
    t75 := g4;
    t76 := t75;
  end;
  Print_signed_newline(t76);
  t77 := g2;
  t78 := g2;
  if Not_equal_f64(t77, t78) then begin
    t79 := g3;
    t81 := t79;
  end else begin
    t80 := g4;
    t81 := t80;
  end;
  Print_signed_newline(t81);
  t82 := g0;
  t83 := g1;
  if Less_f64(t82, t83) then begin
    t84 := g0;
    t86 := t84;
  end else begin
    t85 := g1;
    t86 := t85;
  end;
  Print_f64_newline(t86);
  t87 := g1;
  t88 := g0;
  if Greater_f64(t87, t88) then begin
    t89 := g1;
    Print_f64_newline(t89);
  end else begin
    t90 := g0;
    Print_f64_newline(t90);
  end;
end.
