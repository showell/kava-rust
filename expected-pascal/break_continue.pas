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
function f0(l0: Int64): Int64; forward;
function f1(a0: Int64; a1: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000000);
    Leave_call;
    Result := t2;
    Exit;
  end else begin
  end;
  t3 := l0;
  t4 := g2;
  if Equal_integer(t3, t4) then begin
    t5 := Int64($0000000000000001);
    Leave_call;
    Result := t5;
    Exit;
  end else begin
  end;
  t6 := Int64($0000000000000002);
  Leave_call;
  Result := t6;
  Exit;
end;

function f1(a0: Int64; a1: Int64): Int64;
var
  l0: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  t2 := Length(a0);
  l3 := t2;
  while True do begin
    t3 := l1;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    l4 := t6;
    t23 := Int64($0000000000000002);
    if Equal_integer(t6, t23) then begin
      t24 := Int64($0000000000000000);
      l5 := t24;
    end else begin
      t26 := g2;
      if Equal_integer(t6, t26) then begin
        t27 := Int64($0000000000000001);
        l5 := t27;
      end else begin
        t28 := Int64($0000000000000002);
        l5 := t28;
      end;
    end;
    t7 := l5;
    l2 := t7;
    t17 := Int64($0000000000000000);
    if Equal_integer(t7, t17) then begin
      t9 := l1;
      t10 := Int64($0000000000000001);
      t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
      l1 := t11;
      Continue;
    end else begin
      t16 := Int64($0000000000000001);
      if Equal_integer(t7, t16) then begin
        Break;
      end else begin
        t12 := l0;
        t13 := l1;
        t14 := Index(a1, t13, 'kava: index out of bounds'#10, 1);
        t15 := Add_i64(t12, t14, 'kava: i64 overflow'#10, 1);
        l0 := t15;
      end;
    end;
    t18 := l1;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    l1 := t20;
  end;
  t21 := l0;
  Leave_call;
  Result := t21;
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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($000000000000000A);
  t2 := Int64($0000000000000002);
  t3 := Int64($0000000000000014);
  t4 := Int64($0000000000000003);
  t5 := Int64($000000000000001E);
  t6 := Int64($0000000000000004);
  t7 := Int64($0000000000000028);
  t8 := Int64($0000000000000005);
  t9 := Int64($0000000000000032);
  Make_array(0, 8, [t0, t2, t4, t6, t8], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [t1, t3, t5, t7, t9], 'kava: out of memory'#10, 1);
  t10 := Int64($000000000000000A);
  g0 := t10;
  t11 := Int64($0000000000000003);
  g1 := t11;
  t12 := Int64($0000000000000004);
  g2 := t12;
  t13 := Int64($0000000000000007);
  g3 := t13;
  t14 := Int64($0000000000000000);
  g4 := t14;
  t15 := Int64($0000000000000000);
  g5 := t15;
  while True do begin
    t16 := g4;
    if not (Less_signed(t16, t10)) then Break;
    t18 := g4;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g4 := t20;
    t22 := Int64($0000000000000002);
    t23 := Remainder_signed(t20, t22, 'kava: division by zero'#10, 1);
    t24 := Int64($0000000000000000);
    if Equal_integer(t23, t24) then begin
      Continue;
    end else begin
    end;
    if Greater_signed(t20, t13) then begin
      Break;
    end else begin
    end;
    t27 := g5;
    t29 := Add_i64(t27, t20, 'kava: i64 overflow'#10, 1);
    g5 := t29;
  end;
  t30 := g5;
  Print_signed_newline(t30);
  t31 := Int64($0000000000000000);
  g6 := t31;
  t32 := Int64($0000000000000000);
  g7 := t32;
  g14 := t10;
  while True do begin
    t34 := g7;
    if not (Less_signed(t34, t10)) then Break;
    t36 := g7;
    t37 := Int64($0000000000000002);
    if Equal_integer(t36, t37) then begin
      t38 := Int64($0000000000000001);
      t44 := t38;
    end else begin
      t39 := g7;
      if Equal_integer(t39, t12) then begin
        t41 := Int64($0000000000000001);
        t43 := t41;
      end else begin
        t42 := Int64($0000000000000000);
        t43 := t42;
      end;
      t44 := t43;
    end;
    t45 := Int64($0000000000000000);
    if Not_equal_integer(t44, t45) then begin
      t46 := g7;
      t47 := Int64($0000000000000001);
      t48 := Add_i64(t46, t47, 'kava: i64 overflow'#10, 1);
      g7 := t48;
      Continue;
    end else begin
    end;
    t49 := g7;
    if Equal_integer(t49, t13) then begin
      Break;
    end else begin
    end;
    t51 := g6;
    t52 := g7;
    t53 := Add_i64(t51, t52, 'kava: i64 overflow'#10, 1);
    g6 := t53;
    t54 := g7;
    t55 := Int64($0000000000000001);
    t56 := Add_i64(t54, t55, 'kava: i64 overflow'#10, 1);
    g7 := t56;
  end;
  t57 := g6;
  Print_signed_newline(t57);
  t58 := Int64($0000000000000000);
  g8 := t58;
  t59 := Int64($0000000000000000);
  g9 := t59;
  g15 := t12;
  while True do begin
    t61 := g9;
    if not (Less_signed(t61, t12)) then Break;
    t63 := g9;
    t64 := Int64($0000000000000001);
    if Equal_integer(t63, t64) then begin
      t65 := g9;
      t66 := Int64($0000000000000001);
      t67 := Add_i64(t65, t66, 'kava: i64 overflow'#10, 1);
      g9 := t67;
      Continue;
    end else begin
    end;
    t68 := Int64($0000000000000000);
    g10 := t68;
    g16 := t12;
    while True do begin
      t70 := g10;
      if not (Less_signed(t70, t12)) then Break;
      t72 := g10;
      t73 := Int64($0000000000000001);
      if Equal_integer(t72, t73) then begin
        t74 := g10;
        t75 := Int64($0000000000000001);
        t76 := Add_i64(t74, t75, 'kava: i64 overflow'#10, 1);
        g10 := t76;
        Continue;
      end else begin
      end;
      t77 := g10;
      if Equal_integer(t77, t11) then begin
        Break;
      end else begin
      end;
      t79 := g8;
      t80 := g9;
      t82 := Multiply_i64(t80, t10, 'kava: i64 overflow'#10, 1);
      t83 := Add_i64(t79, t82, 'kava: i64 overflow'#10, 1);
      t84 := g10;
      t85 := Add_i64(t83, t84, 'kava: i64 overflow'#10, 1);
      g8 := t85;
      t86 := g10;
      t87 := Int64($0000000000000001);
      t88 := Add_i64(t86, t87, 'kava: i64 overflow'#10, 1);
      g10 := t88;
    end;
    t89 := g9;
    t90 := Int64($0000000000000001);
    t91 := Add_i64(t89, t90, 'kava: i64 overflow'#10, 1);
    g9 := t91;
  end;
  t92 := g8;
  Print_signed_newline(t92);
  t93 := Int64($0000000000000000);
  g11 := t93;
  t94 := Int64($0000000000000000);
  g12 := t94;
  t95 := Int64($0000000000000000);
  g13 := t95;
  g17 := t11;
  while True do begin
    t97 := g13;
    if not (Less_signed(t97, t11)) then Break;
    t99 := Int64($0000000000000000);
    g12 := t99;
    while True do begin
      t100 := g12;
      if not (Less_signed(t100, t12)) then Break;
      t102 := g12;
      t103 := Int64($0000000000000001);
      t104 := Add_i64(t102, t103, 'kava: i64 overflow'#10, 1);
      g12 := t104;
      t106 := Int64($0000000000000002);
      if Equal_integer(t104, t106) then begin
        Continue;
      end else begin
      end;
      t107 := g11;
      t108 := g13;
      t110 := Multiply_i64(t108, t10, 'kava: i64 overflow'#10, 1);
      t111 := Add_i64(t107, t110, 'kava: i64 overflow'#10, 1);
      t113 := Add_i64(t111, t104, 'kava: i64 overflow'#10, 1);
      g11 := t113;
    end;
    t114 := g13;
    t115 := Int64($0000000000000001);
    t116 := Add_i64(t114, t115, 'kava: i64 overflow'#10, 1);
    g13 := t116;
  end;
  t117 := g11;
  Print_signed_newline(t117);
  t118 := Int64($0000000000000000);
  t119 := Int64($0000000000000001);
  t120 := f1(t118, t119);
  Print_signed_newline(t120);
  while True do begin
    t121 := g0;
    t122 := g0;
    if not (Equal_integer(t121, t122)) then Break;
    Break;
  end;
end.
