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
  g37: Int64;
  g38: Int64;
  g39: Int64;
  g40: Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;
procedure f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
function f2(l0: Int64): Int64; forward;
procedure f3(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f4(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f5(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64); forward;
function f6(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := l1;
  Leave_call;
  Result := t1;
  Exit;
end;

procedure f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Push(Int64($0000000000000000), 8, t0, 'kava: out of memory'#10, 1);
  t1 := l1;
  t2 := l2;
  t3 := l3;
  r0 := t1;
  r1 := t2;
  r2 := t3;
  Leave_call;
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
  t1 := Int64($0000000000000000);
  t2 := Concat_string(t0, t1, 'kava: out of memory'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

procedure f3(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l3;
  t2 := Add_f64(t0, t1);
  t3 := l1;
  t4 := l4;
  t5 := Add_f64(t3, t4);
  t6 := l2;
  t7 := l5;
  t8 := Add_f64(t6, t7);
  r0 := t2;
  r1 := t5;
  r2 := t8;
  Leave_call;
  Exit;
end;

procedure f4(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
var
  l7: Int64;
  l8: Int64;
  l9: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := l1;
    t3 := l2;
    t4 := l3;
    r0 := t2;
    r1 := t3;
    r2 := t4;
    Leave_call;
    Exit;
  end else begin
  end;
  t5 := l0;
  t6 := Int64($0000000000000001);
  t7 := Subtract_i64(t5, t6, 'kava: i64 overflow'#10, 1);
  t8 := l1;
  t9 := l2;
  t10 := l3;
  t11 := l4;
  t12 := l5;
  t13 := l6;
  f3(t8, t9, t10, t11, t12, t13, t14, t15, t16);
  t17 := l4;
  t18 := l5;
  t19 := l6;
  f4(t7, t14, t15, t16, t17, t18, t19, t20, t21, t22);
  l7 := t20;
  l8 := t21;
  l9 := t22;
  r0 := t20;
  r1 := t21;
  r2 := t22;
  Leave_call;
  Exit;
end;

procedure f5(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64);
var
  l6: Int64;
  l7: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := l1;
    t3 := l2;
    t4 := l3;
    t5 := l4;
    t6 := l5;
    r0 := t2;
    r1 := t3;
    r2 := t4;
    r3 := t5;
    r4 := t6;
    Leave_call;
    Exit;
  end else begin
  end;
  t7 := l2;
  t8 := Int64($0000000000000000);
  if Equal_integer(t7, t8) then begin
    t9 := Int64($0000000000000001);
    t11 := t9;
  end else begin
    t10 := Int64($0000000000000000);
    t11 := t10;
  end;
  l6 := t11;
  t12 := l5;
  t13 := Int64($0000000000000001);
  t14 := Add_narrow(t12, t13, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  l7 := t14;
  t15 := l0;
  t16 := Int64($0000000000000001);
  t17 := Subtract_i64(t15, t16, 'kava: i64 overflow'#10, 1);
  t18 := l1;
  t19 := Int64($0000000000000001);
  t20 := Concat_string(t18, t19, 'kava: out of memory'#10, 1);
  t22 := l3;
  t23 := Int64($0000000000000002);
  t24 := Add_i64(t22, t23, 'kava: i64 overflow'#10, 1);
  t25 := l4;
  t26 := Int64($3FE0000000000000);
  t27 := Add_f64(t25, t26);
  f5(t17, t20, t11, t24, t27, t14, t29, t30, t31, t32, t33);
  r0 := t29;
  r1 := t30;
  r2 := t31;
  r3 := t32;
  r4 := t33;
  Leave_call;
  Exit;
end;

function f6(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64): Int64;
var
  l9: Int64;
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
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := l4;
  t5 := l5;
  t6 := l6;
  f4(t0, t1, t2, t3, t4, t5, t6, t7, t8, t9);
  l9 := t8;
  t11 := l7;
  t12 := To_f64_signed(t11);
  t13 := Add_f64(t8, t12);
  t14 := l8;
  t15 := Add_f64(t13, t14);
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Size_string_table(21);
  Set_string_lit(0, '!');
  Set_string_lit(1, '.');
  Set_string_lit(2, 'hi');
  Set_string_lit(3, 'hi!');
  Set_string_lit(4, 'BUG_SEG_START');
  Set_string_lit(5, 'BUG_SEG_UPD');
  Set_string_lit(6, 'BUG_FN_PICK');
  Set_string_lit(7, 'BUG_MAIN_PICK');
  Set_string_lit(8, 'BUG_ACC');
  Set_string_lit(9, 'BUG_WALKED');
  Set_string_lit(10, 'go');
  Set_string_lit(11, 'go...');
  Set_string_lit(12, 'BUG_MARKER_EQ');
  Set_string_lit(13, 'BUG_EQ');
  Set_string_lit(14, 'NAN_EQ_FALSE');
  Set_string_lit(15, 'NAN_NE_TRUE');
  Set_string_lit(16, 'BUG_NE');
  Set_string_lit(17, 'NOT_NAN_EQ_TRUE');
  Set_string_lit(18, 'BUG_NOT_EQ');
  Set_string_lit(19, 'BUG_NOT_NE');
  Set_string_lit(20, 'NOT_NAN_NE_FALSE');
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t0 := Int64($4034000000000000);
  t1 := Int64($4034000000000000);
  if not (Equal_f64(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 119, column 1): got ');
    Diagnostic_f64(t0);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := Int64($4034000000000000);
  Print_f64_newline(t2);
  t3 := Int64($0000000000000002);
  t4 := f2(t3);
  g0 := t4;
  t6 := Int64($0000000000000003);
  if Equal_string(t4, t6) then begin
    t7 := Int64($0000000000000002);
    if Not_equal_string(t7, t4) then begin
      t9 := Int64($0000000000000001);
      t11 := t9;
    end else begin
      t10 := Int64($0000000000000000);
      t11 := t10;
    end;
    t13 := t11;
  end else begin
    t12 := Int64($0000000000000000);
    t13 := t12;
  end;
  t14 := Int64($0000000000000000);
  if Not_equal_integer(t13, t14) then begin
    t16 := String_length(t4);
    t17 := Int64($0000000000000003);
    if not (Equal_integer(t16, t17)) then begin
      Diagnostic_text('kava: expect failed (line 127, column 3): got ');
      Diagnostic_signed(t16);
      Diagnostic_text(', expected == ');
      Diagnostic_signed(t17);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    Print_string_newline(t4);
  end else begin
  end;
  t19 := Int64($4023000000000000);
  t20 := Int64($4023000000000000);
  if not (Equal_f64(t19, t20)) then begin
    Diagnostic_text('kava: expect failed (line 133, column 1): got ');
    Diagnostic_f64(t19);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t20);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t21 := Int64($4023000000000000);
  Print_f64_newline(t21);
  t22 := Int64($4014000000000000);
  t23 := Int64($4014000000000000);
  if not (Equal_f64(t22, t23)) then begin
    Diagnostic_text('kava: expect failed (line 146, column 1): got ');
    Diagnostic_f64(t22);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t23);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t24 := Int64($4034000000000000);
  t25 := Int64($4034000000000000);
  if not (Equal_f64(t24, t25)) then begin
    Diagnostic_text('kava: expect failed (line 147, column 1): got ');
    Diagnostic_f64(t24);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t25);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := Int64($4008000000000000);
  t27 := Int64($4008000000000000);
  if not (Equal_f64(t26, t27)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_f64(t26);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t27);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t28 := Int64($402C000000000000);
  t29 := Int64($402C000000000000);
  if not (Equal_f64(t28, t29)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_f64(t28);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t29);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t30 := Int64($4014000000000000);
  t31 := Int64($4014000000000000);
  if not (Equal_f64(t30, t31)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_f64(t30);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t31);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t32 := Int64($402C000000000000);
  Print_f64_newline(t32);
  t33 := Int64($000000000000001E);
  t34 := Int64($4008000000000000);
  t35 := f0(t33, t34);
  t36 := Int64($000000000000000A);
  t37 := Int64($3FF0000000000000);
  t38 := f0(t36, t37);
  t39 := Int64($0000000000000014);
  t40 := Int64($4000000000000000);
  t41 := f0(t39, t40);
  g1 := t38;
  g2 := t41;
  g3 := t35;
  t43 := Int64($3FF0000000000000);
  if not (Equal_f64(t38, t43)) then begin
    Diagnostic_text('kava: expect failed (line 170, column 1): got ');
    Diagnostic_f64(t38);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t43);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t45 := Int64($4000000000000000);
  if not (Equal_f64(t41, t45)) then begin
    Diagnostic_text('kava: expect failed (line 171, column 1): got ');
    Diagnostic_f64(t41);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t45);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t47 := Int64($4008000000000000);
  if not (Equal_f64(t35, t47)) then begin
    Diagnostic_text('kava: expect failed (line 172, column 1): got ');
    Diagnostic_f64(t35);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t47);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t48 := Int64($0000000000000028);
  f1(t48, t38, t41, t35, t52, t53, t54);
  t55 := Int64($000000000000003C);
  t56 := Int64($4018000000000000);
  t57 := f0(t55, t56);
  t58 := Int64($0000000000000032);
  t59 := Int64($4010000000000000);
  t60 := f0(t58, t59);
  g4 := t60;
  g5 := t53;
  g6 := t57;
  t62 := Int64($4010000000000000);
  if not (Equal_f64(t60, t62)) then begin
    Diagnostic_text('kava: expect failed (line 182, column 1): got ');
    Diagnostic_f64(t60);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t62);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t64 := Int64($4000000000000000);
  if not (Equal_f64(t53, t64)) then begin
    Diagnostic_text('kava: expect failed (line 183, column 1): got ');
    Diagnostic_f64(t53);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t64);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t66 := Int64($4018000000000000);
  if not (Equal_f64(t57, t66)) then begin
    Diagnostic_text('kava: expect failed (line 184, column 1): got ');
    Diagnostic_f64(t57);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t66);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t67 := Length(Int64($0000000000000000));
  t68 := Int64($0000000000000006);
  if not (Equal_integer(t67, t68)) then begin
    Diagnostic_text('kava: expect failed (line 185, column 1): got ');
    Diagnostic_signed(t67);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t68);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t69 := Int64($0000000000000000);
  t70 := Index(Int64($0000000000000000), t69, 'kava: index out of bounds'#10, 1);
  t71 := Int64($000000000000001E);
  if not (Equal_integer(t70, t71)) then begin
    Diagnostic_text('kava: expect failed (line 186, column 1): got ');
    Diagnostic_signed(t70);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t71);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t72 := Int64($0000000000000001);
  t73 := Index(Int64($0000000000000000), t72, 'kava: index out of bounds'#10, 1);
  t74 := Int64($000000000000000A);
  if not (Equal_integer(t73, t74)) then begin
    Diagnostic_text('kava: expect failed (line 187, column 1): got ');
    Diagnostic_signed(t73);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t74);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t75 := Int64($0000000000000002);
  t76 := Index(Int64($0000000000000000), t75, 'kava: index out of bounds'#10, 1);
  t77 := Int64($0000000000000014);
  if not (Equal_integer(t76, t77)) then begin
    Diagnostic_text('kava: expect failed (line 188, column 1): got ');
    Diagnostic_signed(t76);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t77);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t78 := Int64($0000000000000003);
  t79 := Index(Int64($0000000000000000), t78, 'kava: index out of bounds'#10, 1);
  t80 := Int64($0000000000000028);
  if not (Equal_integer(t79, t80)) then begin
    Diagnostic_text('kava: expect failed (line 189, column 1): got ');
    Diagnostic_signed(t79);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t80);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t81 := Int64($0000000000000004);
  t82 := Index(Int64($0000000000000000), t81, 'kava: index out of bounds'#10, 1);
  t83 := Int64($000000000000003C);
  if not (Equal_integer(t82, t83)) then begin
    Diagnostic_text('kava: expect failed (line 190, column 1): got ');
    Diagnostic_signed(t82);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t83);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t84 := Int64($0000000000000005);
  t85 := Index(Int64($0000000000000000), t84, 'kava: index out of bounds'#10, 1);
  t86 := Int64($0000000000000032);
  if not (Equal_integer(t85, t86)) then begin
    Diagnostic_text('kava: expect failed (line 191, column 1): got ');
    Diagnostic_signed(t85);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t86);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t87 := Length(Int64($0000000000000000));
  Print_signed_newline(t87);
  g30 := t60;
  g31 := t53;
  g32 := t57;
  g7 := t60;
  g8 := t53;
  g9 := t57;
  if Not_equal_f64(t60, t60) then begin
    t100 := Int64($0000000000000001);
    t102 := t100;
  end else begin
    t101 := Int64($0000000000000000);
    t102 := t101;
  end;
  g33 := t102;
  t104 := Int64($0000000000000001);
  if Not_equal_integer(t102, t104) then begin
    if Not_equal_f64(t53, t53) then begin
      t105 := Int64($0000000000000001);
      t107 := t105;
    end else begin
      t106 := Int64($0000000000000000);
      t107 := t106;
    end;
    g33 := t107;
  end else begin
  end;
  t108 := g33;
  t109 := Int64($0000000000000001);
  if Not_equal_integer(t108, t109) then begin
    if Not_equal_f64(t57, t57) then begin
      t110 := Int64($0000000000000001);
      t112 := t110;
    end else begin
      t111 := Int64($0000000000000000);
      t112 := t111;
    end;
    g33 := t112;
  end else begin
  end;
  t113 := g33;
  t114 := Int64($0000000000000000);
  if Not_equal_integer(t113, t114) then begin
    t115 := Int64($0000000000000007);
    Print_string_newline(t115);
  end else begin
  end;
  t116 := Int64($3FF0000000000000);
  t117 := Int64($3FF0000000000000);
  if not (Equal_f64(t116, t117)) then begin
    Diagnostic_text('kava: expect failed (line 205, column 1): got ');
    Diagnostic_f64(t116);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t117);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t118 := Int64($0000000000000000);
  t119 := Int64($0000000000000000);
  t120 := Int64($0000000000000000);
  g10 := t118;
  g11 := t119;
  g12 := t120;
  t121 := Int64($0000000000000000);
  g13 := t121;
  while True do begin
    t122 := g13;
    t123 := Int64($0000000000000004);
    if not (Less_signed(t122, t123)) then Break;
    t124 := g10;
    t125 := g11;
    t126 := g12;
    t127 := Int64($3FF8000000000000);
    t128 := Int64($4004000000000000);
    t129 := Int64($BFE0000000000000);
    f3(t124, t125, t126, t127, t128, t129, t130, t131, t132);
    g10 := t130;
    g11 := t131;
    g12 := t132;
    t133 := g13;
    t134 := Int64($0000000000000001);
    t135 := Add_i64(t133, t134, 'kava: i64 overflow'#10, 1);
    g13 := t135;
  end;
  t136 := g10;
  t137 := g11;
  t138 := g12;
  t139 := Int64($4018000000000000);
  t140 := Int64($4024000000000000);
  t141 := Int64($C000000000000000);
  if Not_equal_f64(t136, t139) then begin
    t142 := Int64($0000000000000001);
    t144 := t142;
  end else begin
    t143 := Int64($0000000000000000);
    t144 := t143;
  end;
  g34 := t144;
  t146 := Int64($0000000000000001);
  if Not_equal_integer(t144, t146) then begin
    if Not_equal_f64(t137, t140) then begin
      t147 := Int64($0000000000000001);
      t149 := t147;
    end else begin
      t148 := Int64($0000000000000000);
      t149 := t148;
    end;
    g34 := t149;
  end else begin
  end;
  t150 := g34;
  t151 := Int64($0000000000000001);
  if Not_equal_integer(t150, t151) then begin
    if Not_equal_f64(t138, t141) then begin
      t152 := Int64($0000000000000001);
      t154 := t152;
    end else begin
      t153 := Int64($0000000000000000);
      t154 := t153;
    end;
    g34 := t154;
  end else begin
  end;
  t155 := g34;
  t156 := Int64($0000000000000000);
  if Not_equal_integer(t155, t156) then begin
    t157 := Int64($0000000000000008);
    Print_string_newline(t157);
  end else begin
  end;
  t158 := g10;
  Print_f64_newline(t158);
  t159 := g11;
  Print_f64_newline(t159);
  t160 := g12;
  Print_f64_newline(t160);
  t161 := Int64($0000000000000004);
  t162 := Int64($0000000000000000);
  t163 := Int64($0000000000000000);
  t164 := Int64($0000000000000000);
  t165 := Int64($3FF8000000000000);
  t166 := Int64($4004000000000000);
  t167 := Int64($BFE0000000000000);
  f4(t161, t162, t163, t164, t165, t166, t167, t168, t169, t170);
  g14 := t168;
  g15 := t169;
  g16 := t170;
  t174 := g10;
  t175 := g11;
  t176 := g12;
  if Not_equal_f64(t168, t174) then begin
    t177 := Int64($0000000000000001);
    t179 := t177;
  end else begin
    t178 := Int64($0000000000000000);
    t179 := t178;
  end;
  g35 := t179;
  t181 := Int64($0000000000000001);
  if Not_equal_integer(t179, t181) then begin
    if Not_equal_f64(t169, t175) then begin
      t182 := Int64($0000000000000001);
      t184 := t182;
    end else begin
      t183 := Int64($0000000000000000);
      t184 := t183;
    end;
    g35 := t184;
  end else begin
  end;
  t185 := g35;
  t186 := Int64($0000000000000001);
  if Not_equal_integer(t185, t186) then begin
    if Not_equal_f64(t170, t176) then begin
      t187 := Int64($0000000000000001);
      t189 := t187;
    end else begin
      t188 := Int64($0000000000000000);
      t189 := t188;
    end;
    g35 := t189;
  end else begin
  end;
  t190 := g35;
  t191 := Int64($0000000000000000);
  if Not_equal_integer(t190, t191) then begin
    t192 := Int64($0000000000000009);
    Print_string_newline(t192);
  end else begin
  end;
  t193 := Int64($0000000000000004);
  t194 := Int64($0000000000000000);
  t195 := Int64($0000000000000000);
  t196 := Int64($0000000000000000);
  t197 := Int64($3FF8000000000000);
  t198 := Int64($4004000000000000);
  t199 := Int64($BFE0000000000000);
  t200 := Int64($000000000000000A);
  t201 := Int64($3FD0000000000000);
  t202 := f6(t193, t194, t195, t196, t197, t198, t199, t200, t201);
  g17 := t202;
  t204 := Int64($4034400000000000);
  if not (Equal_f64(t202, t204)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_f64(t202);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t204);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t202);
  t206 := Int64($000000000000000A);
  t207 := Int64($0000000000000000);
  t208 := Int64($0000000000000001);
  t209 := Int64($4000000000000000);
  t210 := Int64($0000000000000005);
  g18 := t206;
  g19 := t207;
  g20 := t208;
  g21 := t209;
  g22 := t210;
  t211 := Int64($0000000000000003);
  t212 := Int64($000000000000000A);
  t213 := Int64($0000000000000000);
  t214 := Int64($0000000000000001);
  t215 := Int64($4000000000000000);
  t216 := Int64($0000000000000005);
  f5(t211, t212, t213, t214, t215, t216, t217, t218, t219, t220, t221);
  g23 := t217;
  g24 := t218;
  g25 := t219;
  g26 := t220;
  g27 := t221;
  t223 := Int64($000000000000000B);
  if not (Equal_string(t217, t223)) then begin
    Diagnostic_text('kava: expect failed (line 240, column 1): got ');
    Diagnostic_string(t217);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t223);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t225 := Int64($0000000000000001);
  if not (Equal_integer(t218, t225)) then begin
    Diagnostic_text('kava: expect failed (line 241, column 1): got ');
    case t218 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(', expected == ');
    case t225 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t227 := Int64($0000000000000007);
  if not (Equal_integer(t219, t227)) then begin
    Diagnostic_text('kava: expect failed (line 242, column 1): got ');
    Diagnostic_signed(t219);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t227);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t229 := Int64($400C000000000000);
  if not (Equal_f64(t220, t229)) then begin
    Diagnostic_text('kava: expect failed (line 243, column 1): got ');
    Diagnostic_f64(t220);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t229);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t231 := Int64($0000000000000008);
  if not (Equal_integer(t221, t231)) then begin
    Diagnostic_text('kava: expect failed (line 244, column 1): got ');
    Diagnostic_unsigned(t221);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t231);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t237 := g18;
  t238 := g19;
  t239 := g20;
  t240 := g21;
  t241 := g22;
  if Equal_string(t217, t237) then begin
    t242 := Int64($0000000000000001);
    t244 := t242;
  end else begin
    t243 := Int64($0000000000000000);
    t244 := t243;
  end;
  g36 := t244;
  t246 := Int64($0000000000000000);
  if Not_equal_integer(t244, t246) then begin
    if Equal_integer(t218, t238) then begin
      t247 := Int64($0000000000000001);
      t249 := t247;
    end else begin
      t248 := Int64($0000000000000000);
      t249 := t248;
    end;
    g36 := t249;
  end else begin
  end;
  t250 := g36;
  t251 := Int64($0000000000000000);
  if Not_equal_integer(t250, t251) then begin
    if Equal_integer(t219, t239) then begin
      t252 := Int64($0000000000000001);
      t254 := t252;
    end else begin
      t253 := Int64($0000000000000000);
      t254 := t253;
    end;
    g36 := t254;
  end else begin
  end;
  t255 := g36;
  t256 := Int64($0000000000000000);
  if Not_equal_integer(t255, t256) then begin
    if Equal_f64(t220, t240) then begin
      t257 := Int64($0000000000000001);
      t259 := t257;
    end else begin
      t258 := Int64($0000000000000000);
      t259 := t258;
    end;
    g36 := t259;
  end else begin
  end;
  t260 := g36;
  t261 := Int64($0000000000000000);
  if Not_equal_integer(t260, t261) then begin
    if Equal_integer(t221, t241) then begin
      t262 := Int64($0000000000000001);
      t264 := t262;
    end else begin
      t263 := Int64($0000000000000000);
      t264 := t263;
    end;
    g36 := t264;
  end else begin
  end;
  t265 := g36;
  t266 := Int64($0000000000000000);
  if Not_equal_integer(t265, t266) then begin
    t267 := Int64($000000000000000C);
    Print_string_newline(t267);
  end else begin
  end;
  Print_string_newline(t217);
  case t218 of
    0: WriteLn('TagKind.Alpha');
    1: WriteLn('TagKind.Beta');
  end;
  Print_signed_newline(t219);
  Print_f64_newline(t220);
  Print_unsigned_newline(t221);
  t273 := Int64($0000000000000000);
  t274 := Int64($0000000000000000);
  t275 := Divide_f64(t273, t274);
  g28 := t275;
  g29 := t275;
  t279 := Int64($0000000000000001);
  g37 := t279;
  if Equal_f64(t275, t275) then begin
    t280 := Int64($0000000000000001);
    t282 := t280;
  end else begin
    t281 := Int64($0000000000000000);
    t282 := t281;
  end;
  g37 := t282;
  t284 := Int64($0000000000000000);
  if Not_equal_integer(t282, t284) then begin
    t285 := Int64($0000000000000001);
    g37 := t285;
  end else begin
  end;
  t286 := g37;
  t287 := Int64($0000000000000000);
  if Not_equal_integer(t286, t287) then begin
    t288 := Int64($000000000000000D);
    Print_string_newline(t288);
  end else begin
    t289 := Int64($000000000000000E);
    Print_string_newline(t289);
  end;
  t292 := Int64($0000000000000000);
  g38 := t292;
  if Not_equal_f64(t275, t275) then begin
    t293 := Int64($0000000000000001);
    t295 := t293;
  end else begin
    t294 := Int64($0000000000000000);
    t295 := t294;
  end;
  g38 := t295;
  t297 := Int64($0000000000000001);
  if Not_equal_integer(t295, t297) then begin
    t298 := Int64($0000000000000000);
    g38 := t298;
  end else begin
  end;
  t299 := g38;
  t300 := Int64($0000000000000000);
  if Not_equal_integer(t299, t300) then begin
    t301 := Int64($000000000000000F);
    Print_string_newline(t301);
  end else begin
    t302 := Int64($0000000000000010);
    Print_string_newline(t302);
  end;
  t305 := Int64($0000000000000000);
  g39 := t305;
  if Not_equal_f64(t275, t275) then begin
    t306 := Int64($0000000000000001);
    t308 := t306;
  end else begin
    t307 := Int64($0000000000000000);
    t308 := t307;
  end;
  g39 := t308;
  t310 := Int64($0000000000000001);
  if Not_equal_integer(t308, t310) then begin
    t311 := Int64($0000000000000000);
    g39 := t311;
  end else begin
  end;
  t312 := g39;
  t313 := Int64($0000000000000000);
  if Not_equal_integer(t312, t313) then begin
    t314 := Int64($0000000000000011);
    Print_string_newline(t314);
  end else begin
    t315 := Int64($0000000000000012);
    Print_string_newline(t315);
  end;
  t318 := Int64($0000000000000001);
  g40 := t318;
  if Equal_f64(t275, t275) then begin
    t319 := Int64($0000000000000001);
    t321 := t319;
  end else begin
    t320 := Int64($0000000000000000);
    t321 := t320;
  end;
  g40 := t321;
  t323 := Int64($0000000000000000);
  if Not_equal_integer(t321, t323) then begin
    t324 := Int64($0000000000000001);
    g40 := t324;
  end else begin
  end;
  t325 := g40;
  t326 := Int64($0000000000000000);
  if Not_equal_integer(t325, t326) then begin
    t327 := Int64($0000000000000013);
    Print_string_newline(t327);
  end else begin
    t328 := Int64($0000000000000014);
    Print_string_newline(t328);
  end;
end.
