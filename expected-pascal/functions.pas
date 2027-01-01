program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
function f0(l0: Int64): Int64; forward;
function f1(): Int64; forward;
function f2(l0: Int64; l1: Int64): Int64; forward;
function f3(l0: Int64): Int64; forward;
function f4(l0: Int64): Int64; forward;
function f5(l0: Int64): Int64; forward;
function f6(l0: Int64): Int64; forward;
function f7(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000000);
    t7 := t2;
  end else begin
    t3 := l0;
    t4 := Int64($0000000000000001);
    t5 := Subtract_narrow(t3, t4, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    t6 := f0(t5);
    t7 := t6;
  end;
  Leave_call;
  Result := t7;
  Exit;
end;

function f1(): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000007);
  Leave_call;
  Result := t0;
  Exit;
end;

function f2(l0: Int64; l1: Int64): Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l1;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t10 := t2;
  end else begin
    t3 := l0;
    t4 := l0;
    t5 := l1;
    t6 := Int64($0000000000000001);
    t7 := Subtract_narrow(t5, t6, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    t8 := f2(t4, t7);
    t9 := Multiply_u64(t3, t8, 'kava: u64 overflow'#10, 1);
    t10 := t9;
  end;
  Leave_call;
  Result := t10;
  Exit;
end;

function f3(l0: Int64): Int64;
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := Int64($0000000000000001);
  l2 := t1;
  t2 := Int64($0000000000000000);
  l3 := t2;
  t3 := Int64($0000000000000000);
  l4 := t3;
  while True do begin
    t4 := l4;
    t5 := l0;
    if not (Less_unsigned(t4, t5)) then Break;
    t6 := l1;
    t7 := l2;
    t8 := Add_u64(t6, t7, 'kava: u64 overflow'#10, 1);
    l3 := t8;
    t9 := l2;
    l1 := t9;
    l2 := t8;
    t11 := l4;
    t12 := Int64($0000000000000001);
    t13 := Add_u64(t11, t12, 'kava: u64 overflow'#10, 1);
    l4 := t13;
  end;
  t14 := l1;
  Leave_call;
  Result := t14;
  Exit;
end;

function f4(l0: Int64): Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := l0;
    if not (Less_unsigned(t1, t2)) then Break;
    t3 := l1;
    t4 := l1;
    t5 := Multiply_u64(t3, t4, 'kava: u64 overflow'#10, 1);
    t6 := l0;
    if Greater_unsigned(t5, t6) then begin
      t7 := l1;
      Leave_call;
      Result := t7;
      Exit;
    end else begin
    end;
    t8 := l1;
    t9 := Int64($0000000000000001);
    t10 := Add_u64(t8, t9, 'kava: u64 overflow'#10, 1);
    l1 := t10;
  end;
  t11 := l0;
  Leave_call;
  Result := t11;
  Exit;
end;

function f5(l0: Int64): Int64;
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
  t16: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  while True do begin
    t1 := l1;
    t2 := l0;
    if not (Less_unsigned(t1, t2)) then Break;
    t3 := l1;
    t4 := l1;
    t5 := Multiply_narrow(t3, t4, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    t6 := l0;
    if Equal_integer(t5, t6) then begin
      t7 := l1;
      Leave_call;
      Result := t7;
      Exit;
    end else begin
      t8 := l1;
      t9 := l1;
      t10 := Multiply_narrow(t8, t9, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
      t11 := l0;
      if Greater_unsigned(t10, t11) then begin
        t12 := l0;
        Leave_call;
        Result := t12;
        Exit;
      end else begin
      end;
    end;
    t13 := l1;
    t14 := Int64($0000000000000001);
    t15 := Add_narrow(t13, t14, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    l1 := t15;
  end;
  t16 := l0;
  Leave_call;
  Result := t16;
  Exit;
end;

function f6(l0: Int64): Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  t2 := Divide_unsigned(t0, t1, 'kava: division by zero'#10, 1);
  l1 := t2;
  t5 := Add_narrow(t2, t2, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t6 := l0;
  if not (Less_equal_unsigned(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 99, column 3): got ');
    Diagnostic_unsigned(t5);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Leave_call;
  Result := t2;
  Exit;
end;

function f7(l0: Int64): Int64;
var
  l1: Int64;
  l2: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  l1 := t0;
  t1 := Int64($FFFFFFFFFFFFFFFF);
  l2 := t1;
  t2 := Int64($FFFFFFFFFFFFFFFF);
  t3 := Int64($0000000000000002);
  if not (Greater_unsigned(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 155, column 3): got ');
    Diagnostic_unsigned(t2);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Leave_call;
  Result := t0;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($7FFFFFFFFFFFFFFE);
  t1 := Int64($7FFFFFFFFFFFFFFE);
  if not (Equal_integer(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 102, column 1): got ');
    Diagnostic_signed(t0);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := Int64($000000007FFFFFFE);
  t3 := Int64($000000007FFFFFFE);
  if not (Equal_integer(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 103, column 1): got ');
    Diagnostic_signed(t2);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($8000000000000000);
  t5 := Int64($8000000000000000);
  if not (Equal_integer(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 104, column 1): got ');
    Diagnostic_unsigned(t4);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := Int64($FFFFFFFFFFFFFFFE);
  t7 := Int64($FFFFFFFFFFFFFFFE);
  if not (Equal_integer(t6, t7)) then begin
    Diagnostic_text('kava: expect failed (line 105, column 1): got ');
    Diagnostic_unsigned(t6);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t7);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t8 := Int64($00000000EE6B2800);
  t9 := Int64($00000000EE6B2800);
  if not (Equal_integer(t8, t9)) then begin
    Diagnostic_text('kava: expect failed (line 106, column 1): got ');
    Diagnostic_unsigned(t8);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t9);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t10 := Int64($00000000000000C8);
  t11 := Int64($00000000000000C8);
  if not (Equal_integer(t10, t11)) then begin
    Diagnostic_text('kava: expect failed (line 107, column 1): got ');
    Diagnostic_unsigned(t10);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t11);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t12 := Int64($FFFFFFFFFFFFFFFB);
  t13 := Int64($FFFFFFFFFFFFFFFB);
  if not (Equal_integer(t12, t13)) then begin
    Diagnostic_text('kava: expect failed (line 111, column 1): got ');
    Diagnostic_signed(t12);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t13);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t14 := Int64($0000000000000005);
  t15 := Int64($0000000000000005);
  if not (Equal_integer(t14, t15)) then begin
    Diagnostic_text('kava: expect failed (line 112, column 1): got ');
    Diagnostic_signed(t14);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t15);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t16 := Int64($00000000000000C8);
  t17 := f0(t16);
  t18 := Int64($0000000000000000);
  if not (Equal_integer(t17, t18)) then begin
    Diagnostic_text('kava: expect failed (line 113, column 1): got ');
    Diagnostic_unsigned(t17);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t18);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t19 := Int64($0000000000000002);
  t20 := Int64($FFFFFFFFFFFFFFFF);
  if not (Less_unsigned(t19, t20)) then begin
    Diagnostic_text('kava: expect failed (line 115, column 1): got ');
    Diagnostic_unsigned(t19);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t20);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t21 := Int64($FFFFFFFFFFFFFFFE);
  t22 := Int64($FFFFFFFFFFFFFFFE);
  if not (Equal_integer(t21, t22)) then begin
    Diagnostic_text('kava: expect failed (line 116, column 1): got ');
    Diagnostic_unsigned(t21);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t22);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t23 := Int64($0000000000000007);
  t24 := Int64($0000000000000007);
  if not (Equal_integer(t23, t24)) then begin
    Diagnostic_text('kava: expect failed (line 117, column 1): got ');
    Diagnostic_unsigned(t23);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t24);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t25 := Int64($000000000000009D);
  t26 := Int64($000000000000009D);
  if not (Equal_integer(t25, t26)) then begin
    Diagnostic_text('kava: expect failed (line 118, column 1): got ');
    Diagnostic_unsigned(t25);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t26);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t27 := Int64($0000000000000013);
  t28 := Int64($0000000000000013);
  if not (Equal_integer(t27, t28)) then begin
    Diagnostic_text('kava: expect failed (line 119, column 1): got ');
    Diagnostic_unsigned(t27);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t28);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t29 := Int64($0000000000000007);
  t30 := Int64($0000000000000007);
  if not (Equal_integer(t29, t30)) then begin
    Diagnostic_text('kava: expect failed (line 120, column 1): got ');
    Diagnostic_signed(t29);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t30);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t31 := Int64($FFFFFFFFFFFFFFF9);
  t32 := Int64($FFFFFFFFFFFFFFF9);
  if not (Equal_integer(t31, t32)) then begin
    Diagnostic_text('kava: expect failed (line 122, column 1): got ');
    Diagnostic_signed(t31);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t32);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t33 := Int64($FFFFFFFFFFFFFFFF);
  t34 := Int64($FFFFFFFFFFFFFFFF);
  if not (Equal_integer(t33, t34)) then begin
    Diagnostic_text('kava: expect failed (line 123, column 1): got ');
    Diagnostic_unsigned(t33);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t34);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t35 := Int64($0000000000000002);
  t36 := Int64($000000000000003F);
  t37 := f2(t35, t36);
  t38 := Int64($8000000000000000);
  if not (Equal_integer(t37, t38)) then begin
    Diagnostic_text('kava: expect failed (line 124, column 1): got ');
    Diagnostic_unsigned(t37);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t38);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t39 := Int64($0000000000000003);
  t40 := Int64($0000000000000000);
  t41 := f2(t39, t40);
  t42 := Int64($0000000000000001);
  if not (Equal_integer(t41, t42)) then begin
    Diagnostic_text('kava: expect failed (line 125, column 1): got ');
    Diagnostic_unsigned(t41);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t42);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t43 := Int64($0000000000000007);
  t44 := Int64($0000000000000002);
  if Greater_unsigned(t43, t44) then begin
    t45 := f1();
    t47 := t45;
  end else begin
    t46 := Int64($0000000000000001);
    t47 := t46;
  end;
  g2 := t47;
  t109 := Int64($0000000000000002);
  t110 := Add_narrow(t47, t109, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t111 := Int64($0000000000000001);
  t48 := Add_narrow(t110, t111, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t49 := Int64($000000000000000A);
  if not (Equal_integer(t48, t49)) then begin
    Diagnostic_text('kava: expect failed (line 126, column 1): got ');
    Diagnostic_unsigned(t48);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t49);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t50 := Int64($0000000000000000);
  t51 := f3(t50);
  t52 := Int64($0000000000000000);
  if not (Equal_integer(t51, t52)) then begin
    Diagnostic_text('kava: expect failed (line 127, column 1): got ');
    Diagnostic_unsigned(t51);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t52);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t53 := Int64($0000000000000001);
  t54 := f3(t53);
  t55 := Int64($0000000000000001);
  if not (Equal_integer(t54, t55)) then begin
    Diagnostic_text('kava: expect failed (line 128, column 1): got ');
    Diagnostic_unsigned(t54);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t55);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t56 := Int64($000000000000005A);
  t57 := f3(t56);
  t58 := Int64($27F80DDAA1BA7878);
  if not (Equal_integer(t57, t58)) then begin
    Diagnostic_text('kava: expect failed (line 129, column 1): got ');
    Diagnostic_unsigned(t57);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t58);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t59 := Int64($0000000000000003);
  t60 := Int64($0000000000000003);
  if not (Equal_integer(t59, t60)) then begin
    Diagnostic_text('kava: expect failed (line 130, column 1): got ');
    Diagnostic_unsigned(t59);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t60);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t61 := Int64($0000000000000003);
  t62 := Int64($0000000000000003);
  if not (Equal_integer(t61, t62)) then begin
    Diagnostic_text('kava: expect failed (line 131, column 1): got ');
    Diagnostic_unsigned(t61);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t62);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t63 := Int64($0000000000000032);
  t64 := f4(t63);
  t65 := Int64($0000000000000008);
  if not (Equal_integer(t64, t65)) then begin
    Diagnostic_text('kava: expect failed (line 132, column 1): got ');
    Diagnostic_unsigned(t64);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t65);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t66 := Int64($0000000000000000);
  t67 := f4(t66);
  t68 := Int64($0000000000000000);
  if not (Equal_integer(t67, t68)) then begin
    Diagnostic_text('kava: expect failed (line 133, column 1): got ');
    Diagnostic_unsigned(t67);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t68);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t69 := Int64($FFFFFFFFFFFFFFFF);
  t70 := Int64($FFFFFFFFFFFFFFFF);
  if not (Equal_integer(t69, t70)) then begin
    Diagnostic_text('kava: expect failed (line 135, column 1): got ');
    Diagnostic_signed(t69);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t70);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t71 := Int64($FFFFFFFFFFFFFFFF);
  t72 := Int64($0000000000000000);
  if not (Less_signed(t71, t72)) then begin
    Diagnostic_text('kava: expect failed (line 136, column 1): got ');
    Diagnostic_signed(t71);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t72);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t73 := Int64($0000000000000000);
  t74 := Int64($0000000000000000);
  if not (Equal_integer(t73, t74)) then begin
    Diagnostic_text('kava: expect failed (line 137, column 1): got ');
    Diagnostic_signed(t73);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t74);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t75 := Int64($0000000000000001);
  t76 := Int64($0000000000000001);
  if not (Equal_integer(t75, t76)) then begin
    Diagnostic_text('kava: expect failed (line 138, column 1): got ');
    Diagnostic_signed(t75);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t76);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t77 := Int64($00000000000000FF);
  t78 := f6(t77);
  t79 := Int64($000000000000007F);
  if not (Equal_integer(t78, t79)) then begin
    Diagnostic_text('kava: expect failed (line 139, column 1): got ');
    Diagnostic_unsigned(t78);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t79);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t80 := Int64($0000000000000031);
  t81 := f5(t80);
  t82 := Int64($0000000000000007);
  if not (Equal_integer(t81, t82)) then begin
    Diagnostic_text('kava: expect failed (line 140, column 1): got ');
    Diagnostic_unsigned(t81);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t82);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t83 := Int64($0000000000000032);
  t84 := f5(t83);
  t85 := Int64($0000000000000032);
  if not (Equal_integer(t84, t85)) then begin
    Diagnostic_text('kava: expect failed (line 141, column 1): got ');
    Diagnostic_unsigned(t84);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t85);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t86 := Int64($0000000000000000);
  t87 := f5(t86);
  t88 := Int64($0000000000000000);
  if not (Equal_integer(t87, t88)) then begin
    Diagnostic_text('kava: expect failed (line 142, column 1): got ');
    Diagnostic_unsigned(t87);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t88);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t89 := Int64($0000000000000000);
  g0 := t89;
  while True do begin
    t90 := g0;
    t91 := Int64($00000000000007D0);
    if not (Less_unsigned(t90, t91)) then Break;
    t92 := Int64($0000000000000032);
    t93 := f4(t92);
    t94 := Int64($0000000000000008);
    if not (Equal_integer(t93, t94)) then begin
      Diagnostic_text('kava: expect failed (line 146, column 3): got ');
      Diagnostic_unsigned(t93);
      Diagnostic_text(', expected == ');
      Diagnostic_unsigned(t94);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t95 := Int64($0000000000000031);
    t96 := f5(t95);
    t97 := Int64($0000000000000007);
    if not (Equal_integer(t96, t97)) then begin
      Diagnostic_text('kava: expect failed (line 147, column 3): got ');
      Diagnostic_unsigned(t96);
      Diagnostic_text(', expected == ');
      Diagnostic_unsigned(t97);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t98 := g0;
    t99 := Int64($0000000000000001);
    t100 := Add_narrow(t98, t99, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    g0 := t100;
  end;
  t101 := Int64($0000000000000008);
  g1 := t101;
  t102 := Int64($0000000000000009);
  g1 := t102;
  t103 := Int64($0000000000000004);
  t104 := f7(t103);
  t105 := Int64($0000000000000004);
  if not (Equal_integer(t104, t105)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_unsigned(t104);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t105);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t106 := g1;
  t107 := Int64($0000000000000009);
  if not (Equal_integer(t106, t107)) then begin
    Diagnostic_text('kava: expect failed (line 159, column 1): got ');
    Diagnostic_unsigned(t106);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t107);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
