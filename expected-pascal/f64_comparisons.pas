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
  Size_array_table(0, 67108864);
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
  t7 := Int64($3FF0000000000000);
  t8 := Int64($4000000000000000);
  if Less_f64(t7, t8) then begin
    t9 := Int64($0000000000000001);
    t11 := t9;
  end else begin
    t10 := Int64($0000000000000000);
    t11 := t10;
  end;
  Print_signed_newline(t11);
  t12 := Int64($3FF0000000000000);
  t13 := Int64($4000000000000000);
  if Less_equal_f64(t12, t13) then begin
    t14 := Int64($0000000000000001);
    t16 := t14;
  end else begin
    t15 := Int64($0000000000000000);
    t16 := t15;
  end;
  Print_signed_newline(t16);
  t17 := Int64($3FF0000000000000);
  t18 := Int64($4000000000000000);
  if Greater_f64(t17, t18) then begin
    t19 := Int64($0000000000000001);
    t21 := t19;
  end else begin
    t20 := Int64($0000000000000000);
    t21 := t20;
  end;
  Print_signed_newline(t21);
  t22 := Int64($3FF0000000000000);
  t23 := Int64($4000000000000000);
  if Greater_equal_f64(t22, t23) then begin
    t24 := Int64($0000000000000001);
    t26 := t24;
  end else begin
    t25 := Int64($0000000000000000);
    t26 := t25;
  end;
  Print_signed_newline(t26);
  t27 := Int64($3FF0000000000000);
  t28 := Int64($4000000000000000);
  if Equal_f64(t27, t28) then begin
    t29 := Int64($0000000000000001);
    t31 := t29;
  end else begin
    t30 := Int64($0000000000000000);
    t31 := t30;
  end;
  Print_signed_newline(t31);
  t32 := Int64($3FF0000000000000);
  t33 := Int64($4000000000000000);
  if Not_equal_f64(t32, t33) then begin
    t34 := Int64($0000000000000001);
    t36 := t34;
  end else begin
    t35 := Int64($0000000000000000);
    t36 := t35;
  end;
  Print_signed_newline(t36);
  t37 := Int64($3FF0000000000000);
  t38 := Int64($3FF0000000000000);
  if Less_equal_f64(t37, t38) then begin
    t39 := Int64($0000000000000001);
    t41 := t39;
  end else begin
    t40 := Int64($0000000000000000);
    t41 := t40;
  end;
  Print_signed_newline(t41);
  t42 := Int64($3FF0000000000000);
  t43 := Int64($3FF0000000000000);
  if Greater_equal_f64(t42, t43) then begin
    t44 := Int64($0000000000000001);
    t46 := t44;
  end else begin
    t45 := Int64($0000000000000000);
    t46 := t45;
  end;
  Print_signed_newline(t46);
  t47 := Int64($3FF0000000000000);
  t48 := Int64($3FF0000000000000);
  if Equal_f64(t47, t48) then begin
    t49 := Int64($0000000000000001);
    t51 := t49;
  end else begin
    t50 := Int64($0000000000000000);
    t51 := t50;
  end;
  Print_signed_newline(t51);
  t52 := g2;
  t53 := Int64($3FF0000000000000);
  if Less_f64(t52, t53) then begin
    t54 := Int64($0000000000000001);
    t56 := t54;
  end else begin
    t55 := Int64($0000000000000000);
    t56 := t55;
  end;
  Print_signed_newline(t56);
  t57 := g2;
  t58 := Int64($3FF0000000000000);
  if Less_equal_f64(t57, t58) then begin
    t59 := Int64($0000000000000001);
    t61 := t59;
  end else begin
    t60 := Int64($0000000000000000);
    t61 := t60;
  end;
  Print_signed_newline(t61);
  t62 := g2;
  t63 := Int64($3FF0000000000000);
  if Greater_f64(t62, t63) then begin
    t64 := Int64($0000000000000001);
    t66 := t64;
  end else begin
    t65 := Int64($0000000000000000);
    t66 := t65;
  end;
  Print_signed_newline(t66);
  t67 := g2;
  t68 := Int64($3FF0000000000000);
  if Greater_equal_f64(t67, t68) then begin
    t69 := Int64($0000000000000001);
    t71 := t69;
  end else begin
    t70 := Int64($0000000000000000);
    t71 := t70;
  end;
  Print_signed_newline(t71);
  t72 := g2;
  t73 := g2;
  if Equal_f64(t72, t73) then begin
    t74 := Int64($0000000000000001);
    t76 := t74;
  end else begin
    t75 := Int64($0000000000000000);
    t76 := t75;
  end;
  Print_signed_newline(t76);
  t77 := g2;
  t78 := g2;
  if Not_equal_f64(t77, t78) then begin
    t79 := Int64($0000000000000001);
    t81 := t79;
  end else begin
    t80 := Int64($0000000000000000);
    t81 := t80;
  end;
  Print_signed_newline(t81);
  t82 := Int64($3FF0000000000000);
  t83 := Int64($4000000000000000);
  if Less_f64(t82, t83) then begin
    t84 := Int64($3FF0000000000000);
    t86 := t84;
  end else begin
    t85 := Int64($4000000000000000);
    t86 := t85;
  end;
  Print_f64_newline(t86);
  t87 := Int64($4000000000000000);
  t88 := Int64($3FF0000000000000);
  if Greater_f64(t87, t88) then begin
    t89 := Int64($4000000000000000);
    Print_f64_newline(t89);
  end else begin
    t90 := Int64($3FF0000000000000);
    Print_f64_newline(t90);
  end;
end.
