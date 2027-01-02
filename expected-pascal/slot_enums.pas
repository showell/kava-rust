program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  sg0: array[0..19] of Int64;
  sg1: array[0..17] of Int64;
  sg2: array[0..19] of Int64;
  sg3: array[0..17] of Int64;
  sg4: array[0..17] of Int64;
  sg5: array[0..17] of Int64;
  sg6: array[0..19] of Int64;
  sg7: array[0..19] of Int64;
  sg8: array[0..17] of Int64;
  sg9: array[0..19] of Int64;
  sg10: array[0..19] of Int64;
  sg11: array[0..19] of Int64;
  sg12: array[0..19] of Int64;
  sg13: array[0..19] of Int64;
  sg14: array[0..17] of Int64;
  sg15: array[0..19] of Int64;
  sg16: array[0..19] of Int64;
  sg17: array[0..17] of Int64;
  sg18: array[0..17] of Int64;
  sg19: array[0..17] of Int64;
  sg20: array[0..19] of Int64;
  sg21: array[0..19] of Int64;
  sg22: array[0..19] of Int64;
  sg23: array[0..19] of Int64;
procedure f0(l0: Int64; l1: Int64; l2: Int64; var sret: array of Int64; sret_off: Int64); forward;
procedure f1(constref sp0: array of Int64; sp0_off: Int64; var sret: array of Int64; sret_off: Int64); forward;
function f2(constref sp0: array of Int64; sp0_off: Int64): Int64; forward;
function f3(constref sp0: array of Int64; sp0_off: Int64; constref sp1: array of Int64; sp1_off: Int64): Int64; forward;
function f4(constref sp0: array of Int64; sp0_off: Int64; constref sp1: array of Int64; sp1_off: Int64): Int64; forward;

procedure f0(l0: Int64; l1: Int64; l2: Int64; var sret: array of Int64; sret_off: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  sret[sret_off] := t0;
  t1 := l1;
  sret[sret_off + 1] := t1;
  t2 := l2;
  sret[sret_off + 2] := t2;
  t3 := l0;
  sret[sret_off + 3] := t3;
  t4 := l0;
  t5 := Int64($0000000000000001);
  t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 4] := t6;
  t7 := l0;
  t8 := Int64($0000000000000002);
  t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 5] := t9;
  t10 := l0;
  t11 := Int64($0000000000000003);
  t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 6] := t12;
  t13 := l0;
  t14 := Int64($0000000000000004);
  t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 7] := t15;
  t16 := l0;
  t17 := Int64($0000000000000005);
  t18 := Add_i64(t16, t17, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 8] := t18;
  t19 := l0;
  t20 := Int64($0000000000000006);
  t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 9] := t21;
  t22 := l0;
  t23 := Int64($0000000000000007);
  t24 := Add_i64(t22, t23, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 10] := t24;
  t25 := l0;
  t26 := Int64($0000000000000008);
  t27 := Add_i64(t25, t26, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 11] := t27;
  t28 := l0;
  t29 := Int64($0000000000000009);
  t30 := Add_i64(t28, t29, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 12] := t30;
  t31 := l0;
  t32 := Int64($000000000000000A);
  t33 := Add_i64(t31, t32, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 13] := t33;
  t34 := l0;
  t35 := Int64($000000000000000B);
  t36 := Add_i64(t34, t35, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 14] := t36;
  t37 := l0;
  t38 := Int64($000000000000000C);
  t39 := Add_i64(t37, t38, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 15] := t39;
  t40 := l0;
  t41 := Int64($000000000000000D);
  t42 := Add_i64(t40, t41, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 16] := t42;
  t43 := l0;
  t44 := Int64($000000000000000E);
  t45 := Add_i64(t43, t44, 'kava: i64 overflow'#10, 1);
  sret[sret_off + 17] := t45;
  Leave_call;
  Exit;
end;

procedure f1(constref sp0: array of Int64; sp0_off: Int64; var sret: array of Int64; sret_off: Int64);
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
  sl0: array[0..17] of Int64;
begin
  Enter_slot_call(1000, 144, 4194304, 'kava: call stack too deep'#10, 1);
  Slot_zero(sl0, 0, 18);
  t0 := sp0[sp0_off];
  t11 := Int64($0000000000000000);
  if Equal_integer(t0, t11) then begin
    t1 := Int64($0000000000000000);
    t2 := Int64($0000000000000000);
    t3 := Int64($0000000000000000);
    f0(t1, t2, t3, sret, sret_off);
  end else begin
    t10 := Int64($0000000000000001);
    if Equal_integer(t0, t10) then begin
      t4 := sp0[sp0_off + 1];
      t5 := sp0[sp0_off + 2];
      t6 := Int64($3FF0000000000000);
      f0(t4, t6, t5, sret, sret_off);
    end else begin
      Slot_copy(sl0, 0, sp0, sp0_off + 1, 18);
      t7 := sp0[sp0_off + 19];
      Slot_copy(sret, sret_off, sl0, 0, 18);
      t8 := sl0[1];
      t9 := Add_f64(t8, t7);
      sret[sret_off + 1] := t9;
    end;
  end;
  Leave_slot_call(144);
  Exit;
end;

function f2(constref sp0: array of Int64; sp0_off: Int64): Int64;
var
  l0: Int64;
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
  sl0: array[0..17] of Int64;
begin
  Enter_slot_call(1000, 144, 4194304, 'kava: call stack too deep'#10, 1);
  Slot_zero(sl0, 0, 18);
  t0 := sp0[sp0_off];
  t11 := Int64($0000000000000000);
  if Equal_integer(t0, t11) then begin
    t1 := Int64($BFF0000000000000);
    l0 := t1;
  end else begin
    t10 := Int64($0000000000000001);
    if Equal_integer(t0, t10) then begin
      t2 := sp0[sp0_off + 1];
      t3 := To_f64_signed(t2);
      l0 := t3;
    end else begin
      Slot_copy(sl0, 0, sp0, sp0_off + 1, 18);
      t4 := sp0[sp0_off + 19];
      t5 := sl0[0];
      t6 := To_f64_signed(t5);
      t7 := sl0[1];
      t8 := Add_f64(t6, t7);
      t9 := Add_f64(t8, t4);
      l0 := t9;
    end;
  end;
  t12 := l0;
  Leave_slot_call(144);
  Result := t12;
  Exit;
end;

function f3(constref sp0: array of Int64; sp0_off: Int64; constref sp1: array of Int64; sp1_off: Int64): Int64;
var
  l0: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := sp0[sp0_off];
  t1 := sp1[sp1_off];
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000000);
    t4 := t3;
  end;
  l0 := t4;
  t6 := Int64($0000000000000000);
  if Not_equal_integer(t4, t6) then begin
    t7 := sp0[sp0_off + 1];
    t8 := sp1[sp1_off + 1];
    if Equal_f64(t7, t8) then begin
      t9 := Int64($0000000000000001);
      t11 := t9;
    end else begin
      t10 := Int64($0000000000000000);
      t11 := t10;
    end;
    l0 := t11;
  end else begin
  end;
  t12 := l0;
  t13 := Int64($0000000000000000);
  if Not_equal_integer(t12, t13) then begin
    t14 := sp0[sp0_off + 2];
    t15 := sp1[sp1_off + 2];
    if Equal_string(t14, t15) then begin
      t16 := Int64($0000000000000001);
      t18 := t16;
    end else begin
      t17 := Int64($0000000000000000);
      t18 := t17;
    end;
    l0 := t18;
  end else begin
  end;
  t19 := l0;
  t20 := Int64($0000000000000000);
  if Not_equal_integer(t19, t20) then begin
    t21 := sp0[sp0_off + 3];
    t22 := sp1[sp1_off + 3];
    if Equal_integer(t21, t22) then begin
      t23 := Int64($0000000000000001);
      t25 := t23;
    end else begin
      t24 := Int64($0000000000000000);
      t25 := t24;
    end;
    l0 := t25;
  end else begin
  end;
  t26 := l0;
  t27 := Int64($0000000000000000);
  if Not_equal_integer(t26, t27) then begin
    t28 := sp0[sp0_off + 4];
    t29 := sp1[sp1_off + 4];
    if Equal_integer(t28, t29) then begin
      t30 := Int64($0000000000000001);
      t32 := t30;
    end else begin
      t31 := Int64($0000000000000000);
      t32 := t31;
    end;
    l0 := t32;
  end else begin
  end;
  t33 := l0;
  t34 := Int64($0000000000000000);
  if Not_equal_integer(t33, t34) then begin
    t35 := sp0[sp0_off + 5];
    t36 := sp1[sp1_off + 5];
    if Equal_integer(t35, t36) then begin
      t37 := Int64($0000000000000001);
      t39 := t37;
    end else begin
      t38 := Int64($0000000000000000);
      t39 := t38;
    end;
    l0 := t39;
  end else begin
  end;
  t40 := l0;
  t41 := Int64($0000000000000000);
  if Not_equal_integer(t40, t41) then begin
    t42 := sp0[sp0_off + 6];
    t43 := sp1[sp1_off + 6];
    if Equal_integer(t42, t43) then begin
      t44 := Int64($0000000000000001);
      t46 := t44;
    end else begin
      t45 := Int64($0000000000000000);
      t46 := t45;
    end;
    l0 := t46;
  end else begin
  end;
  t47 := l0;
  t48 := Int64($0000000000000000);
  if Not_equal_integer(t47, t48) then begin
    t49 := sp0[sp0_off + 7];
    t50 := sp1[sp1_off + 7];
    if Equal_integer(t49, t50) then begin
      t51 := Int64($0000000000000001);
      t53 := t51;
    end else begin
      t52 := Int64($0000000000000000);
      t53 := t52;
    end;
    l0 := t53;
  end else begin
  end;
  t54 := l0;
  t55 := Int64($0000000000000000);
  if Not_equal_integer(t54, t55) then begin
    t56 := sp0[sp0_off + 8];
    t57 := sp1[sp1_off + 8];
    if Equal_integer(t56, t57) then begin
      t58 := Int64($0000000000000001);
      t60 := t58;
    end else begin
      t59 := Int64($0000000000000000);
      t60 := t59;
    end;
    l0 := t60;
  end else begin
  end;
  t61 := l0;
  t62 := Int64($0000000000000000);
  if Not_equal_integer(t61, t62) then begin
    t63 := sp0[sp0_off + 9];
    t64 := sp1[sp1_off + 9];
    if Equal_integer(t63, t64) then begin
      t65 := Int64($0000000000000001);
      t67 := t65;
    end else begin
      t66 := Int64($0000000000000000);
      t67 := t66;
    end;
    l0 := t67;
  end else begin
  end;
  t68 := l0;
  t69 := Int64($0000000000000000);
  if Not_equal_integer(t68, t69) then begin
    t70 := sp0[sp0_off + 10];
    t71 := sp1[sp1_off + 10];
    if Equal_integer(t70, t71) then begin
      t72 := Int64($0000000000000001);
      t74 := t72;
    end else begin
      t73 := Int64($0000000000000000);
      t74 := t73;
    end;
    l0 := t74;
  end else begin
  end;
  t75 := l0;
  t76 := Int64($0000000000000000);
  if Not_equal_integer(t75, t76) then begin
    t77 := sp0[sp0_off + 11];
    t78 := sp1[sp1_off + 11];
    if Equal_integer(t77, t78) then begin
      t79 := Int64($0000000000000001);
      t81 := t79;
    end else begin
      t80 := Int64($0000000000000000);
      t81 := t80;
    end;
    l0 := t81;
  end else begin
  end;
  t82 := l0;
  t83 := Int64($0000000000000000);
  if Not_equal_integer(t82, t83) then begin
    t84 := sp0[sp0_off + 12];
    t85 := sp1[sp1_off + 12];
    if Equal_integer(t84, t85) then begin
      t86 := Int64($0000000000000001);
      t88 := t86;
    end else begin
      t87 := Int64($0000000000000000);
      t88 := t87;
    end;
    l0 := t88;
  end else begin
  end;
  t89 := l0;
  t90 := Int64($0000000000000000);
  if Not_equal_integer(t89, t90) then begin
    t91 := sp0[sp0_off + 13];
    t92 := sp1[sp1_off + 13];
    if Equal_integer(t91, t92) then begin
      t93 := Int64($0000000000000001);
      t95 := t93;
    end else begin
      t94 := Int64($0000000000000000);
      t95 := t94;
    end;
    l0 := t95;
  end else begin
  end;
  t96 := l0;
  t97 := Int64($0000000000000000);
  if Not_equal_integer(t96, t97) then begin
    t98 := sp0[sp0_off + 14];
    t99 := sp1[sp1_off + 14];
    if Equal_integer(t98, t99) then begin
      t100 := Int64($0000000000000001);
      t102 := t100;
    end else begin
      t101 := Int64($0000000000000000);
      t102 := t101;
    end;
    l0 := t102;
  end else begin
  end;
  t103 := l0;
  t104 := Int64($0000000000000000);
  if Not_equal_integer(t103, t104) then begin
    t105 := sp0[sp0_off + 15];
    t106 := sp1[sp1_off + 15];
    if Equal_integer(t105, t106) then begin
      t107 := Int64($0000000000000001);
      t109 := t107;
    end else begin
      t108 := Int64($0000000000000000);
      t109 := t108;
    end;
    l0 := t109;
  end else begin
  end;
  t110 := l0;
  t111 := Int64($0000000000000000);
  if Not_equal_integer(t110, t111) then begin
    t112 := sp0[sp0_off + 16];
    t113 := sp1[sp1_off + 16];
    if Equal_integer(t112, t113) then begin
      t114 := Int64($0000000000000001);
      t116 := t114;
    end else begin
      t115 := Int64($0000000000000000);
      t116 := t115;
    end;
    l0 := t116;
  end else begin
  end;
  t117 := l0;
  t118 := Int64($0000000000000000);
  if Not_equal_integer(t117, t118) then begin
    t119 := sp0[sp0_off + 17];
    t120 := sp1[sp1_off + 17];
    if Equal_integer(t119, t120) then begin
      t121 := Int64($0000000000000001);
      t123 := t121;
    end else begin
      t122 := Int64($0000000000000000);
      t123 := t122;
    end;
    l0 := t123;
  end else begin
  end;
  t124 := l0;
  Leave_call;
  Result := t124;
  Exit;
end;

function f4(constref sp0: array of Int64; sp0_off: Int64; constref sp1: array of Int64; sp1_off: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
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
  t0 := sp0[sp0_off];
  t1 := sp1[sp1_off];
  t2 := Int64($0000000000000000);
  l0 := t2;
  if Equal_integer(t0, t1) then begin
    t3 := Int64($0000000000000001);
    l0 := t3;
    t4 := Int64($0000000000000001);
    if Equal_integer(t0, t4) then begin
      t5 := sp0[sp0_off + 1];
      t6 := sp1[sp1_off + 1];
      if Equal_integer(t5, t6) then begin
        t7 := Int64($0000000000000001);
        t9 := t7;
      end else begin
        t8 := Int64($0000000000000000);
        t9 := t8;
      end;
      l1 := t9;
      t11 := Int64($0000000000000000);
      if Not_equal_integer(t9, t11) then begin
        t12 := sp0[sp0_off + 2];
        t13 := sp1[sp1_off + 2];
        if Equal_string(t12, t13) then begin
          t14 := Int64($0000000000000001);
          t16 := t14;
        end else begin
          t15 := Int64($0000000000000000);
          t16 := t15;
        end;
        l1 := t16;
      end else begin
      end;
      t17 := l1;
      l0 := t17;
    end else begin
    end;
    t18 := Int64($0000000000000002);
    if Equal_integer(t0, t18) then begin
      t19 := f3(sp0, sp0_off + 1, sp1, sp1_off + 1);
      l2 := t19;
      t21 := Int64($0000000000000000);
      if Not_equal_integer(t19, t21) then begin
        t22 := sp0[sp0_off + 19];
        t23 := sp1[sp1_off + 19];
        if Equal_f64(t22, t23) then begin
          t24 := Int64($0000000000000001);
          t26 := t24;
        end else begin
          t25 := Int64($0000000000000000);
          t26 := t25;
        end;
        l2 := t26;
      end else begin
      end;
      t27 := l2;
      l0 := t27;
    end else begin
    end;
  end else begin
  end;
  t28 := l0;
  Leave_call;
  Result := t28;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(11);
  Set_string_lit(0, 'empty');
  Set_string_lit(1, 'orig');
  Set_string_lit(2, 'bad');
  Set_string_lit(3, 'hi');
  Set_string_lit(4, 'hel');
  Set_string_lit(5, 'lo');
  Set_string_lit(6, 'hello');
  Set_string_lit(7, 'stale');
  Set_string_lit(8, 'o');
  Set_string_lit(9, 'k');
  Set_string_lit(10, 'ok');
  Slot_zero(sg0, 0, 20);
  t85 := Int64($0000000000000002);
  sg0[0] := t85;
  t86 := Int64($000000000000002A);
  sg0[1] := t86;
  t87 := Int64($400C000000000000);
  sg0[2] := t87;
  t88 := Int64($0000000000000001);
  sg0[3] := t88;
  t89 := Int64($000000000000002A);
  sg0[4] := t89;
  t90 := Int64($000000000000002B);
  sg0[5] := t90;
  t91 := Int64($000000000000002C);
  sg0[6] := t91;
  t92 := Int64($000000000000002D);
  sg0[7] := t92;
  t93 := Int64($000000000000002E);
  sg0[8] := t93;
  t94 := Int64($000000000000002F);
  sg0[9] := t94;
  t95 := Int64($0000000000000030);
  sg0[10] := t95;
  t96 := Int64($0000000000000031);
  sg0[11] := t96;
  t97 := Int64($0000000000000032);
  sg0[12] := t97;
  t98 := Int64($0000000000000033);
  sg0[13] := t98;
  t99 := Int64($0000000000000034);
  sg0[14] := t99;
  t100 := Int64($0000000000000035);
  sg0[15] := t100;
  t101 := Int64($0000000000000036);
  sg0[16] := t101;
  t102 := Int64($0000000000000037);
  sg0[17] := t102;
  t103 := Int64($0000000000000038);
  sg0[18] := t103;
  t104 := Int64($4004000000000000);
  sg0[19] := t104;
  Slot_copy(sg11, 0, sg0, 0, 20);
  t0 := sg11[0];
  t10 := Int64($0000000000000000);
  if Equal_integer(t0, t10) then begin
    t1 := Int64($0000000000000002);
    Print_string_newline(t1);
  end else begin
    t9 := Int64($0000000000000001);
    if Equal_integer(t0, t9) then begin
      t2 := Int64($0000000000000002);
      Print_string_newline(t2);
    end else begin
      Slot_copy(sg1, 0, sg11, 1, 18);
      t3 := sg11[19];
      g0 := t3;
      t4 := Int64($0000000000000000);
      sg0[0] := t4;
      Slot_zero(sg0, 1, 19);
      t5 := sg1[0];
      Print_signed_newline(t5);
      t6 := sg1[2];
      Print_string_newline(t6);
      t7 := sg1[17];
      Print_signed_newline(t7);
      Print_f64_newline(t3);
    end;
  end;
  Slot_copy(sg12, 0, sg0, 0, 20);
  t11 := f2(sg12, 0);
  Print_f64_newline(t11);
  t12 := Int64($0000000000000002);
  sg13[0] := t12;
  t13 := Int64($000000000000000A);
  t14 := Int64($3FF8000000000000);
  t15 := Int64($0000000000000003);
  f0(t13, t14, t15, sg13, 1);
  t16 := Int64($4012000000000000);
  sg13[19] := t16;
  Slot_copy(sg2, 0, sg13, 0, 20);
  Slot_copy(sg15, 0, sg2, 0, 20);
  f1(sg15, 0, sg14, 0);
  Slot_copy(sg3, 0, sg14, 0, 18);
  t17 := sg3[0];
  Print_signed_newline(t17);
  t18 := sg3[1];
  Print_f64_newline(t18);
  t19 := sg3[2];
  Print_string_newline(t19);
  Slot_copy(sg16, 0, sg2, 0, 20);
  t20 := f2(sg16, 0);
  Print_f64_newline(t20);
  t21 := Int64($0000000000000005);
  t22 := Int64($0000000000000000);
  t23 := Int64($0000000000000004);
  t24 := Int64($0000000000000005);
  t25 := Concat_string(t23, t24, 'kava: out of memory'#10, 1);
  f0(t21, t22, t25, sg17, 0);
  Slot_copy(sg4, 0, sg17, 0, 18);
  t26 := Int64($0000000000000005);
  t27 := Int64($8000000000000000);
  t28 := Int64($0000000000000006);
  f0(t26, t27, t28, sg18, 0);
  Slot_copy(sg5, 0, sg18, 0, 18);
  t29 := f3(sg4, 0, sg5, 0);
  case t29 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t30 := f3(sg4, 0, sg5, 0);
  t31 := Int64($0000000000000000);
  if Equal_integer(t30, t31) then begin
    t32 := Int64($0000000000000001);
    t34 := t32;
  end else begin
    t33 := Int64($0000000000000000);
    t34 := t33;
  end;
  case t34 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t35 := Int64($0000000000000002);
  sg6[0] := t35;
  Slot_copy(sg6, 1, sg4, 0, 18);
  t36 := Int64($0000000000000000);
  sg6[19] := t36;
  t37 := Int64($0000000000000002);
  sg7[0] := t37;
  Slot_copy(sg7, 1, sg5, 0, 18);
  t38 := Int64($8000000000000000);
  sg7[19] := t38;
  t39 := f4(sg6, 0, sg7, 0);
  case t39 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t40 := f4(sg6, 0, sg7, 0);
  t41 := Int64($0000000000000000);
  if Equal_integer(t40, t41) then begin
    t42 := Int64($0000000000000001);
    t44 := t42;
  end else begin
    t43 := Int64($0000000000000000);
    t44 := t43;
  end;
  case t44 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t45 := Int64($0000000000000000);
  t46 := Int64($0000000000000000);
  t47 := Divide_f64(t45, t46);
  g1 := t47;
  t48 := Int64($0000000000000005);
  t50 := Int64($0000000000000006);
  f0(t48, t47, t50, sg19, 0);
  Slot_copy(sg8, 0, sg19, 0, 18);
  t51 := f3(sg8, 0, sg8, 0);
  case t51 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t52 := f3(sg8, 0, sg8, 0);
  t53 := Int64($0000000000000000);
  if Equal_integer(t52, t53) then begin
    t54 := Int64($0000000000000001);
    t56 := t54;
  end else begin
    t55 := Int64($0000000000000000);
    t56 := t55;
  end;
  case t56 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t57 := Int64($0000000000000002);
  sg9[0] := t57;
  Slot_copy(sg9, 1, sg8, 0, 18);
  t58 := Int64($3FF0000000000000);
  sg9[19] := t58;
  t59 := f4(sg9, 0, sg9, 0);
  case t59 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t60 := f4(sg9, 0, sg9, 0);
  t61 := Int64($0000000000000000);
  if Equal_integer(t60, t61) then begin
    t62 := Int64($0000000000000001);
    t64 := t62;
  end else begin
    t63 := Int64($0000000000000000);
    t64 := t63;
  end;
  case t64 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t65 := Int64($0000000000000002);
  sg20[0] := t65;
  t66 := Int64($000000000000004D);
  t67 := Int64($4022000000000000);
  t68 := Int64($0000000000000007);
  f0(t66, t67, t68, sg20, 1);
  t69 := Int64($4020000000000000);
  sg20[19] := t69;
  Slot_copy(sg10, 0, sg20, 0, 20);
  t70 := Int64($0000000000000001);
  sg10[0] := t70;
  t71 := Int64($0000000000000007);
  sg10[1] := t71;
  t72 := Int64($0000000000000008);
  t73 := Int64($0000000000000009);
  t74 := Concat_string(t72, t73, 'kava: out of memory'#10, 1);
  sg10[2] := t74;
  Slot_zero(sg10, 3, 17);
  t75 := Int64($0000000000000001);
  sg21[0] := t75;
  t76 := Int64($0000000000000007);
  sg21[1] := t76;
  t77 := Int64($000000000000000A);
  sg21[2] := t77;
  Slot_zero(sg21, 3, 17);
  t78 := f4(sg10, 0, sg21, 0);
  case t78 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t79 := Int64($0000000000000001);
  sg22[0] := t79;
  t80 := Int64($0000000000000008);
  sg22[1] := t80;
  t81 := Int64($000000000000000A);
  sg22[2] := t81;
  Slot_zero(sg22, 3, 17);
  t82 := f4(sg10, 0, sg22, 0);
  case t82 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t83 := Int64($0000000000000000);
  sg23[0] := t83;
  Slot_zero(sg23, 1, 19);
  t84 := f4(sg10, 0, sg23, 0);
  case t84 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
end.
