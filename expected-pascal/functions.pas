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
function f0(l0: Int64): Int64; forward;
function f1(l0: Int64): Int64; forward;
function f2(l0: Int64): Int64; forward;
function f3(l0: Int64): Int64; forward;
function f4(l0: Int64): Int64; forward;
function f5(l0: Int64): Int64; forward;
function f6(l0: Int64): Int64; forward;
function f7(l0: Int64): Int64; forward;
function f8(): Int64; forward;
function f9(l0: Int64; l1: Int64; l2: Int64): Int64; forward;
function f10(l0: Int64; l1: Int64): Int64; forward;
function f11(l0: Int64; l1: Int64): Int64; forward;
function f12(l0: Int64; l1: Int64): Int64; forward;
function f13(l0: Int64): Int64; forward;
function f14(l0: Int64; l1: Int64): Int64; forward;
function f15(l0: Int64): Int64; forward;
function f16(l0: Int64): Int64; forward;
function f17(l0: Int64): Int64; forward;
function f18(l0: Int64): Int64; forward;
function f19(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  t2 := Subtract_u64(t0, t1, 'kava: u64 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f2(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_narrow(t0, t1, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f3(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_u64(t0, t1, 'kava: u64 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f4(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_narrow(t0, t1, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f5(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Add_narrow(t0, t1, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f6(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := l0;
  t2 := Subtract_narrow(t0, t1, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f7(l0: Int64): Int64;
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
    t6 := f7(t5);
    t7 := t6;
  end;
  Leave_call;
  Result := t7;
  Exit;
end;

function f8(): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000007);
  Leave_call;
  Result := t0;
  Exit;
end;

function f9(l0: Int64; l1: Int64; l2: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := Add_narrow(t0, t1, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t3 := l2;
  t4 := Add_narrow(t2, t3, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  Leave_call;
  Result := t4;
  Exit;
end;

function f10(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := Subtract_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

function f11(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l1;
  Leave_call;
  Result := t0;
  Exit;
end;

function f12(l0: Int64; l1: Int64): Int64;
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
    t8 := f12(t4, t7);
    t9 := Multiply_u64(t3, t8, 'kava: u64 overflow'#10, 1);
    t10 := t9;
  end;
  Leave_call;
  Result := t10;
  Exit;
end;

function f13(l0: Int64): Int64;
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
    t10 := l3;
    l2 := t10;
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

function f14(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  if Less_unsigned(t0, t1) then begin
    t2 := l0;
    Leave_call;
    Result := t2;
    Exit;
  end else begin
  end;
  t3 := l1;
  Leave_call;
  Result := t3;
  Exit;
end;

function f15(l0: Int64): Int64;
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

function f16(l0: Int64): Int64;
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := Int64($0000000000000001);
  l2 := t1;
  t2 := l0;
  t3 := l1;
  if Less_signed(t2, t3) then begin
    t4 := l1;
    t5 := l2;
    t6 := Subtract_narrow(t4, t5, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
    Leave_call;
    Result := t6;
    Exit;
  end else begin
    t7 := l0;
    t8 := l1;
    if Equal_integer(t7, t8) then begin
      t9 := l1;
      Leave_call;
      Result := t9;
      Exit;
    end else begin
      t10 := l2;
      Leave_call;
      Result := t10;
      Exit;
    end;
  end;
end;

function f17(l0: Int64): Int64;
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

function f18(l0: Int64): Int64;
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
  t3 := l1;
  t4 := l1;
  t5 := Add_narrow(t3, t4, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t6 := l0;
  if not (Less_equal_unsigned(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 99, column 3): got ');
    Diagnostic_unsigned(t5);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t7 := l1;
  Leave_call;
  Result := t7;
  Exit;
end;

function f19(l0: Int64): Int64;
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
  t2 := l2;
  t3 := Int64($0000000000000002);
  if not (Greater_unsigned(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 155, column 3): got ');
    Diagnostic_unsigned(t2);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := l1;
  Leave_call;
  Result := t4;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FFFFFFFFFFFFFFF);
  t1 := f1(t0);
  t2 := Int64($7FFFFFFFFFFFFFFE);
  if not (Equal_integer(t1, t2)) then begin
    Diagnostic_text('kava: expect failed (line 102, column 1): got ');
    Diagnostic_signed(t1);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t2);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t3 := Int64($000000003FFFFFFF);
  t4 := f2(t3);
  t5 := Int64($000000007FFFFFFE);
  if not (Equal_integer(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 103, column 1): got ');
    Diagnostic_signed(t4);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := Int64($4000000000000000);
  t7 := f3(t6);
  t8 := Int64($8000000000000000);
  if not (Equal_integer(t7, t8)) then begin
    Diagnostic_text('kava: expect failed (line 104, column 1): got ');
    Diagnostic_unsigned(t7);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t8);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t9 := Int64($7FFFFFFFFFFFFFFF);
  t10 := f3(t9);
  t11 := Int64($FFFFFFFFFFFFFFFE);
  if not (Equal_integer(t10, t11)) then begin
    Diagnostic_text('kava: expect failed (line 105, column 1): got ');
    Diagnostic_unsigned(t10);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t11);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t12 := Int64($0000000077359400);
  t13 := f4(t12);
  t14 := Int64($00000000EE6B2800);
  if not (Equal_integer(t13, t14)) then begin
    Diagnostic_text('kava: expect failed (line 106, column 1): got ');
    Diagnostic_unsigned(t13);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t14);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t15 := Int64($0000000000000064);
  t16 := f5(t15);
  t17 := Int64($00000000000000C8);
  if not (Equal_integer(t16, t17)) then begin
    Diagnostic_text('kava: expect failed (line 107, column 1): got ');
    Diagnostic_unsigned(t16);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t17);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t18 := Int64($0000000000000000);
  g0 := t18;
  t19 := Int64($0000000000000005);
  g1 := t19;
  t20 := g0;
  t21 := g1;
  t22 := Subtract_narrow(t20, t21, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  g2 := t22;
  t23 := Int64($0000000000000005);
  t24 := f6(t23);
  t25 := g2;
  if not (Equal_integer(t24, t25)) then begin
    Diagnostic_text('kava: expect failed (line 111, column 1): got ');
    Diagnostic_signed(t24);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t25);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := g2;
  t27 := f6(t26);
  t28 := Int64($0000000000000005);
  if not (Equal_integer(t27, t28)) then begin
    Diagnostic_text('kava: expect failed (line 112, column 1): got ');
    Diagnostic_signed(t27);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t28);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t29 := Int64($00000000000000C8);
  t30 := f7(t29);
  t31 := Int64($0000000000000000);
  if not (Equal_integer(t30, t31)) then begin
    Diagnostic_text('kava: expect failed (line 113, column 1): got ');
    Diagnostic_unsigned(t30);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t31);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t32 := Int64($FFFFFFFFFFFFFFFF);
  g3 := t32;
  t33 := Int64($0000000000000001);
  t34 := f3(t33);
  t35 := g3;
  if not (Less_unsigned(t34, t35)) then begin
    Diagnostic_text('kava: expect failed (line 115, column 1): got ');
    Diagnostic_unsigned(t34);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t35);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t36 := g3;
  t37 := f0(t36);
  t38 := Int64($FFFFFFFFFFFFFFFE);
  if not (Equal_integer(t37, t38)) then begin
    Diagnostic_text('kava: expect failed (line 116, column 1): got ');
    Diagnostic_unsigned(t37);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t38);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t39 := f8();
  t40 := Int64($0000000000000007);
  if not (Equal_integer(t39, t40)) then begin
    Diagnostic_text('kava: expect failed (line 117, column 1): got ');
    Diagnostic_unsigned(t39);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t40);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t41 := Int64($0000000000000064);
  t42 := Int64($0000000000000032);
  t43 := f8();
  t44 := f9(t41, t42, t43);
  t45 := Int64($000000000000009D);
  if not (Equal_integer(t44, t45)) then begin
    Diagnostic_text('kava: expect failed (line 118, column 1): got ');
    Diagnostic_unsigned(t44);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t45);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t46 := f8();
  t47 := Int64($0000000000000001);
  t48 := Int64($0000000000000002);
  t49 := f8();
  t50 := f9(t47, t48, t49);
  t51 := Int64($0000000000000002);
  t52 := f9(t46, t50, t51);
  t53 := Int64($0000000000000013);
  if not (Equal_integer(t52, t53)) then begin
    Diagnostic_text('kava: expect failed (line 119, column 1): got ');
    Diagnostic_unsigned(t52);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t53);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t54 := Int64($000000000000000A);
  t55 := Int64($0000000000000003);
  t56 := f10(t54, t55);
  t57 := Int64($0000000000000007);
  if not (Equal_integer(t56, t57)) then begin
    Diagnostic_text('kava: expect failed (line 120, column 1): got ');
    Diagnostic_signed(t56);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t57);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t58 := Int64($0000000000000000);
  t59 := Int64($0000000000000007);
  t60 := f10(t58, t59);
  g4 := t60;
  t61 := Int64($0000000000000003);
  t62 := Int64($000000000000000A);
  t63 := f10(t61, t62);
  t64 := g4;
  if not (Equal_integer(t63, t64)) then begin
    Diagnostic_text('kava: expect failed (line 122, column 1): got ');
    Diagnostic_signed(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t64);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t65 := Int64($00000000000000FF);
  t66 := g3;
  t67 := f11(t65, t66);
  t68 := Int64($FFFFFFFFFFFFFFFF);
  if not (Equal_integer(t67, t68)) then begin
    Diagnostic_text('kava: expect failed (line 123, column 1): got ');
    Diagnostic_unsigned(t67);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t68);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t69 := Int64($0000000000000002);
  t70 := Int64($000000000000003F);
  t71 := f12(t69, t70);
  t72 := Int64($8000000000000000);
  if not (Equal_integer(t71, t72)) then begin
    Diagnostic_text('kava: expect failed (line 124, column 1): got ');
    Diagnostic_unsigned(t71);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t72);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t73 := Int64($0000000000000003);
  t74 := Int64($0000000000000000);
  t75 := f12(t73, t74);
  t76 := Int64($0000000000000001);
  if not (Equal_integer(t75, t76)) then begin
    Diagnostic_text('kava: expect failed (line 125, column 1): got ');
    Diagnostic_unsigned(t75);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t76);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t77 := f8();
  t78 := Int64($0000000000000002);
  if Greater_unsigned(t77, t78) then begin
    t79 := f8();
    t81 := t79;
  end else begin
    t80 := Int64($0000000000000001);
    t81 := t80;
  end;
  t82 := Int64($0000000000000002);
  t83 := f8();
  t84 := Int64($0000000000000002);
  if Less_unsigned(t83, t84) then begin
    t85 := f8();
    t87 := t85;
  end else begin
    t86 := Int64($0000000000000001);
    t87 := t86;
  end;
  t88 := f9(t81, t82, t87);
  t89 := Int64($000000000000000A);
  if not (Equal_integer(t88, t89)) then begin
    Diagnostic_text('kava: expect failed (line 126, column 1): got ');
    Diagnostic_unsigned(t88);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t89);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t90 := Int64($0000000000000000);
  t91 := f13(t90);
  t92 := Int64($0000000000000000);
  if not (Equal_integer(t91, t92)) then begin
    Diagnostic_text('kava: expect failed (line 127, column 1): got ');
    Diagnostic_unsigned(t91);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t92);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t93 := Int64($0000000000000001);
  t94 := f13(t93);
  t95 := Int64($0000000000000001);
  if not (Equal_integer(t94, t95)) then begin
    Diagnostic_text('kava: expect failed (line 128, column 1): got ');
    Diagnostic_unsigned(t94);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t95);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t96 := Int64($000000000000005A);
  t97 := f13(t96);
  t98 := Int64($27F80DDAA1BA7878);
  if not (Equal_integer(t97, t98)) then begin
    Diagnostic_text('kava: expect failed (line 129, column 1): got ');
    Diagnostic_unsigned(t97);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t98);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t99 := Int64($0000000000000003);
  t100 := Int64($0000000000000009);
  t101 := f14(t99, t100);
  t102 := Int64($0000000000000003);
  if not (Equal_integer(t101, t102)) then begin
    Diagnostic_text('kava: expect failed (line 130, column 1): got ');
    Diagnostic_unsigned(t101);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t102);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t103 := Int64($0000000000000009);
  t104 := Int64($0000000000000003);
  t105 := f14(t103, t104);
  t106 := Int64($0000000000000003);
  if not (Equal_integer(t105, t106)) then begin
    Diagnostic_text('kava: expect failed (line 131, column 1): got ');
    Diagnostic_unsigned(t105);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t106);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t107 := Int64($0000000000000032);
  t108 := f15(t107);
  t109 := Int64($0000000000000008);
  if not (Equal_integer(t108, t109)) then begin
    Diagnostic_text('kava: expect failed (line 132, column 1): got ');
    Diagnostic_unsigned(t108);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t109);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t110 := Int64($0000000000000000);
  t111 := f15(t110);
  t112 := Int64($0000000000000000);
  if not (Equal_integer(t111, t112)) then begin
    Diagnostic_text('kava: expect failed (line 133, column 1): got ');
    Diagnostic_unsigned(t111);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t112);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t113 := g2;
  t114 := f16(t113);
  g5 := t114;
  t115 := g5;
  t116 := g2;
  t117 := f16(t116);
  if not (Equal_integer(t115, t117)) then begin
    Diagnostic_text('kava: expect failed (line 135, column 1): got ');
    Diagnostic_signed(t115);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t117);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t118 := g2;
  t119 := f16(t118);
  t120 := Int64($0000000000000000);
  t121 := f16(t120);
  if not (Less_signed(t119, t121)) then begin
    Diagnostic_text('kava: expect failed (line 136, column 1): got ');
    Diagnostic_signed(t119);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t121);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t122 := Int64($0000000000000000);
  t123 := f16(t122);
  t124 := Int64($0000000000000000);
  if not (Equal_integer(t123, t124)) then begin
    Diagnostic_text('kava: expect failed (line 137, column 1): got ');
    Diagnostic_signed(t123);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t124);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t125 := g1;
  t126 := f16(t125);
  t127 := Int64($0000000000000001);
  if not (Equal_integer(t126, t127)) then begin
    Diagnostic_text('kava: expect failed (line 138, column 1): got ');
    Diagnostic_signed(t126);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t127);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t128 := Int64($00000000000000FF);
  t129 := f18(t128);
  t130 := Int64($000000000000007F);
  if not (Equal_integer(t129, t130)) then begin
    Diagnostic_text('kava: expect failed (line 139, column 1): got ');
    Diagnostic_unsigned(t129);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t130);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t131 := Int64($0000000000000031);
  t132 := f17(t131);
  t133 := Int64($0000000000000007);
  if not (Equal_integer(t132, t133)) then begin
    Diagnostic_text('kava: expect failed (line 140, column 1): got ');
    Diagnostic_unsigned(t132);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t133);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t134 := Int64($0000000000000032);
  t135 := f17(t134);
  t136 := Int64($0000000000000032);
  if not (Equal_integer(t135, t136)) then begin
    Diagnostic_text('kava: expect failed (line 141, column 1): got ');
    Diagnostic_unsigned(t135);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t136);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t137 := Int64($0000000000000000);
  t138 := f17(t137);
  t139 := Int64($0000000000000000);
  if not (Equal_integer(t138, t139)) then begin
    Diagnostic_text('kava: expect failed (line 142, column 1): got ');
    Diagnostic_unsigned(t138);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t139);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t140 := Int64($0000000000000000);
  g6 := t140;
  t141 := Int64($00000000000007D0);
  g7 := t141;
  while True do begin
    t142 := g6;
    t143 := g7;
    if not (Less_unsigned(t142, t143)) then Break;
    t144 := Int64($0000000000000032);
    t145 := f15(t144);
    t146 := Int64($0000000000000008);
    if not (Equal_integer(t145, t146)) then begin
      Diagnostic_text('kava: expect failed (line 146, column 3): got ');
      Diagnostic_unsigned(t145);
      Diagnostic_text(', expected == ');
      Diagnostic_unsigned(t146);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t147 := Int64($0000000000000031);
    t148 := f17(t147);
    t149 := Int64($0000000000000007);
    if not (Equal_integer(t148, t149)) then begin
      Diagnostic_text('kava: expect failed (line 147, column 3): got ');
      Diagnostic_unsigned(t148);
      Diagnostic_text(', expected == ');
      Diagnostic_unsigned(t149);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t150 := g6;
    t151 := Int64($0000000000000001);
    t152 := Add_narrow(t150, t151, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    g6 := t152;
  end;
  t153 := Int64($0000000000000008);
  g8 := t153;
  t154 := g8;
  t155 := Int64($0000000000000001);
  t156 := Add_narrow(t154, t155, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  g8 := t156;
  t157 := Int64($0000000000000004);
  t158 := f19(t157);
  t159 := Int64($0000000000000004);
  if not (Equal_integer(t158, t159)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_unsigned(t158);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t159);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t160 := g8;
  t161 := Int64($0000000000000009);
  if not (Equal_integer(t160, t161)) then begin
    Diagnostic_text('kava: expect failed (line 159, column 1): got ');
    Diagnostic_unsigned(t160);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t161);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
