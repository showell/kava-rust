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
  g41: Int64;
  g42: Int64;
  g43: Int64;
  g44: Int64;
  g45: Int64;
  g46: Int64;
  g47: Int64;
  g48: Int64;
  g49: Int64;
  g50: Int64;
  g51: Int64;
  g52: Int64;
  g53: Int64;
  g54: Int64;
  g55: Int64;
  g56: Int64;
  g57: Int64;
  g58: Int64;
  g59: Int64;
  g60: Int64;
  g61: Int64;
  g62: Int64;
  g63: Int64;
  g64: Int64;
  g65: Int64;
  g66: Int64;
  g67: Int64;
  g68: Int64;
  g69: Int64;
  g70: Int64;
  g71: Int64;
  g72: Int64;
  g73: Int64;
  g74: Int64;
  g75: Int64;
  g76: Int64;
  g77: Int64;
  g78: Int64;
  g79: Int64;
  g80: Int64;
  g81: Int64;
  g82: Int64;
  g83: Int64;
  g84: Int64;
  g85: Int64;
  g86: Int64;
  g87: Int64;
  g88: Int64;
  g89: Int64;
  g90: Int64;
  g91: Int64;
  g92: Int64;
  g93: Int64;
  g94: Int64;
  g95: Int64;
  g96: Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;
procedure f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
function f2(l0: Int64; l1: Int64): Int64; forward;
function f3(l0: Int64): Int64; forward;
procedure f4(l0: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f5(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f6(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f7(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64); forward;
procedure f8(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64); forward;
function f9(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64): Int64; forward;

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

function f2(l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := Add_f64(t0, t1);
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
  t1 := Int64($0000000000000000);
  t2 := Concat_string(t0, t1, 'kava: out of memory'#10, 1);
  Leave_call;
  Result := t2;
  Exit;
end;

procedure f4(l0: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := l0;
  r0 := t0;
  r1 := t1;
  r2 := t2;
  Leave_call;
  Exit;
end;

procedure f5(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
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

procedure f6(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
var
  l7: Int64;
  l8: Int64;
  l9: Int64;
  l10: Int64;
  l11: Int64;
  l12: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  if Equal_integer(t0, t1) then begin
    t2 := l1;
    t3 := l2;
    t4 := l3;
    l10 := t2;
    l11 := t3;
    l12 := t4;
  end else begin
    t5 := l4;
    t6 := l5;
    t7 := l6;
    l10 := t5;
    l11 := t6;
    l12 := t7;
  end;
  t8 := l10;
  t9 := l11;
  t10 := l12;
  l7 := t8;
  l8 := t9;
  l9 := t10;
  r0 := t8;
  r1 := t9;
  r2 := t10;
  Leave_call;
  Exit;
end;

procedure f7(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; var r0: Int64; var r1: Int64; var r2: Int64);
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
  f5(t8, t9, t10, t11, t12, t13, t14, t15, t16);
  t17 := l4;
  t18 := l5;
  t19 := l6;
  f7(t7, t14, t15, t16, t17, t18, t19, t20, t21, t22);
  l7 := t20;
  l8 := t21;
  l9 := t22;
  r0 := t20;
  r1 := t21;
  r2 := t22;
  Leave_call;
  Exit;
end;

procedure f8(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; var r0: Int64; var r1: Int64; var r2: Int64; var r3: Int64; var r4: Int64);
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
  t34: Int64;
  t35: Int64;
  t36: Int64;
  t37: Int64;
  t38: Int64;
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
  t19 := l2;
  t20 := l3;
  t21 := l4;
  t22 := l5;
  t23 := l1;
  t24 := Int64($0000000000000001);
  t25 := Concat_string(t23, t24, 'kava: out of memory'#10, 1);
  t27 := l3;
  t28 := Int64($0000000000000002);
  t29 := Add_i64(t27, t28, 'kava: i64 overflow'#10, 1);
  t30 := l4;
  t31 := Int64($3FE0000000000000);
  t32 := Add_f64(t30, t31);
  f8(t17, t25, t11, t29, t32, t14, t34, t35, t36, t37, t38);
  r0 := t34;
  r1 := t35;
  r2 := t36;
  r3 := t37;
  r4 := t38;
  Leave_call;
  Exit;
end;

function f9(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64; l6: Int64; l7: Int64; l8: Int64): Int64;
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
  f7(t0, t1, t2, t3, t4, t5, t6, t7, t8, t9);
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
  t343: Int64;
  t344: Int64;
  t345: Int64;
  t346: Int64;
  t347: Int64;
  t348: Int64;
  t349: Int64;
  t350: Int64;
  t351: Int64;
  t352: Int64;
  t353: Int64;
  t354: Int64;
  t355: Int64;
  t356: Int64;
  t357: Int64;
  t358: Int64;
  t359: Int64;
  t360: Int64;
  t361: Int64;
  t362: Int64;
  t363: Int64;
  t364: Int64;
  t365: Int64;
  t366: Int64;
  t367: Int64;
  t368: Int64;
  t369: Int64;
  t370: Int64;
  t371: Int64;
  t372: Int64;
  t373: Int64;
  t374: Int64;
  t375: Int64;
  t376: Int64;
  t377: Int64;
  t378: Int64;
  t379: Int64;
  t380: Int64;
  t381: Int64;
  t382: Int64;
  t383: Int64;
  t384: Int64;
  t385: Int64;
  t386: Int64;
  t387: Int64;
  t388: Int64;
  t389: Int64;
  t390: Int64;
  t391: Int64;
  t392: Int64;
  t393: Int64;
  t394: Int64;
  t395: Int64;
  t396: Int64;
  t397: Int64;
  t398: Int64;
  t399: Int64;
  t400: Int64;
  t401: Int64;
  t402: Int64;
  t403: Int64;
  t404: Int64;
  t405: Int64;
  t406: Int64;
  t407: Int64;
  t408: Int64;
  t409: Int64;
  t410: Int64;
  t411: Int64;
  t412: Int64;
  t413: Int64;
  t414: Int64;
  t415: Int64;
  t416: Int64;
  t417: Int64;
  t418: Int64;
  t419: Int64;
  t420: Int64;
  t421: Int64;
  t422: Int64;
  t423: Int64;
  t424: Int64;
  t425: Int64;
  t426: Int64;
  t427: Int64;
  t428: Int64;
  t429: Int64;
  t430: Int64;
  t431: Int64;
  t432: Int64;
  t433: Int64;
  t434: Int64;
  t435: Int64;
  t436: Int64;
  t437: Int64;
  t438: Int64;
  t439: Int64;
  t440: Int64;
  t441: Int64;
  t442: Int64;
  t443: Int64;
  t444: Int64;
  t445: Int64;
  t446: Int64;
  t447: Int64;
  t448: Int64;
  t449: Int64;
  t450: Int64;
  t451: Int64;
  t452: Int64;
  t453: Int64;
  t454: Int64;
  t455: Int64;
  t456: Int64;
  t457: Int64;
  t458: Int64;
  t459: Int64;
  t460: Int64;
  t461: Int64;
  t462: Int64;
  t463: Int64;
  t464: Int64;
  t465: Int64;
  t466: Int64;
  t467: Int64;
  t468: Int64;
  t469: Int64;
  t470: Int64;
  t471: Int64;
  t472: Int64;
  t473: Int64;
  t474: Int64;
  t475: Int64;
  t476: Int64;
  t477: Int64;
  t478: Int64;
  t479: Int64;
  t480: Int64;
  t481: Int64;
  t482: Int64;
  t483: Int64;
  t484: Int64;
  t485: Int64;
  t486: Int64;
  t487: Int64;
  t488: Int64;
  t489: Int64;
  t490: Int64;
  t491: Int64;
  t492: Int64;
  t493: Int64;
  t494: Int64;
  t495: Int64;
  t496: Int64;
  t497: Int64;
  t498: Int64;
  t499: Int64;
  t500: Int64;
  t501: Int64;
  t502: Int64;
  t503: Int64;
  t504: Int64;
  t505: Int64;
  t506: Int64;
  t507: Int64;
  t508: Int64;
  t509: Int64;
  t510: Int64;
  t511: Int64;
  t512: Int64;
  t513: Int64;
  t514: Int64;
  t515: Int64;
  t516: Int64;
  t517: Int64;
  t518: Int64;
  t519: Int64;
  t520: Int64;
  t521: Int64;
  t522: Int64;
  t523: Int64;
  t524: Int64;
  t525: Int64;
  t526: Int64;
  t527: Int64;
  t528: Int64;
  t529: Int64;
  t530: Int64;
  t531: Int64;
  t532: Int64;
  t533: Int64;
  t534: Int64;
  t535: Int64;
  t536: Int64;
  t537: Int64;
  t538: Int64;
  t539: Int64;
  t540: Int64;
  t541: Int64;
  t542: Int64;
  t543: Int64;
  t544: Int64;
  t545: Int64;
  t546: Int64;
  t547: Int64;
  t548: Int64;
  t549: Int64;
  t550: Int64;
  t551: Int64;
  t552: Int64;
  t553: Int64;
  t554: Int64;
  t555: Int64;
  t556: Int64;
  t557: Int64;
  t558: Int64;
  t559: Int64;
  t560: Int64;
  t561: Int64;
  t562: Int64;
  t563: Int64;
  t564: Int64;
  t565: Int64;
  t566: Int64;
  t567: Int64;
  t568: Int64;
  t569: Int64;
  t570: Int64;
  t571: Int64;
  t572: Int64;
  t573: Int64;
  t574: Int64;
  t575: Int64;
  t576: Int64;
  t577: Int64;
  t578: Int64;
  t579: Int64;
  t580: Int64;
  t581: Int64;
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
  t0 := Int64($3FE0000000000000);
  g0 := t0;
  t1 := Int64($4024000000000000);
  g1 := t1;
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t2 := Int64($4029000000000000);
  g2 := t2;
  t3 := Int64($401E000000000000);
  g3 := t3;
  t6 := f2(t2, t3);
  g4 := t6;
  t8 := Int64($4034000000000000);
  if not (Equal_f64(t6, t8)) then begin
    Diagnostic_text('kava: expect failed (line 119, column 1): got ');
    Diagnostic_f64(t6);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t8);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t9 := g2;
  t10 := g3;
  if Not_equal_f64(t9, t10) then begin
    t11 := Int64($0000000000000001);
    t13 := t11;
  end else begin
    t12 := Int64($0000000000000000);
    t13 := t12;
  end;
  g75 := t13;
  t15 := Int64($0000000000000000);
  if Not_equal_integer(t13, t15) then begin
    t17 := Int64($4034000000000000);
    if Equal_f64(t6, t17) then begin
      t18 := Int64($0000000000000001);
      t20 := t18;
    end else begin
      t19 := Int64($0000000000000000);
      t20 := t19;
    end;
    g75 := t20;
  end else begin
  end;
  t21 := g75;
  t22 := Int64($0000000000000000);
  if Not_equal_integer(t21, t22) then begin
    t23 := g2;
    t24 := g3;
    if Not_equal_f64(t23, t24) then begin
      t25 := Int64($0000000000000001);
      t27 := t25;
    end else begin
      t26 := Int64($0000000000000000);
      t27 := t26;
    end;
    g75 := t27;
  end else begin
  end;
  t28 := g75;
  t29 := Int64($0000000000000000);
  if Not_equal_integer(t28, t29) then begin
    Print_f64_newline(t6);
  end else begin
  end;
  t31 := Int64($0000000000000002);
  g5 := t31;
  t33 := f3(t31);
  g6 := t33;
  t35 := Int64($0000000000000003);
  if Equal_string(t33, t35) then begin
    t36 := g5;
    if Not_equal_string(t36, t33) then begin
      t38 := Int64($0000000000000001);
      t40 := t38;
    end else begin
      t39 := Int64($0000000000000000);
      t40 := t39;
    end;
    t42 := t40;
  end else begin
    t41 := Int64($0000000000000000);
    t42 := t41;
  end;
  t43 := Int64($0000000000000000);
  if Not_equal_integer(t42, t43) then begin
    t45 := String_length(t33);
    t46 := Int64($0000000000000003);
    if not (Equal_integer(t45, t46)) then begin
      Diagnostic_text('kava: expect failed (line 127, column 3): got ');
      Diagnostic_signed(t45);
      Diagnostic_text(', expected == ');
      Diagnostic_signed(t46);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    Print_string_newline(t33);
  end else begin
  end;
  t48 := Int64($4008000000000000);
  t49 := Int64($4023000000000000);
  g7 := t48;
  g8 := t49;
  t51 := Int64($4023000000000000);
  if not (Equal_f64(t49, t51)) then begin
    Diagnostic_text('kava: expect failed (line 133, column 1): got ');
    Diagnostic_f64(t49);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t51);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t49);
  t53 := Int64($0000000000000000);
  f4(t53, t54, t55, t56);
  g9 := t54;
  g10 := t55;
  g11 := t56;
  t57 := Int64($3FF0000000000000);
  f4(t57, t58, t59, t60);
  g12 := t58;
  g13 := t59;
  g14 := t60;
  t61 := g9;
  t62 := g10;
  t63 := g11;
  t64 := Int64($4008000000000000);
  t65 := Int64($4010000000000000);
  t66 := Int64($4014000000000000);
  g15 := t61;
  g16 := t62;
  g17 := t63;
  g18 := t64;
  g19 := t65;
  g20 := t66;
  t70 := g9;
  t71 := g10;
  t72 := g11;
  if Not_equal_f64(t61, t70) then begin
    t73 := Int64($0000000000000001);
    t75 := t73;
  end else begin
    t74 := Int64($0000000000000000);
    t75 := t74;
  end;
  g76 := t75;
  t77 := Int64($0000000000000001);
  if Not_equal_integer(t75, t77) then begin
    if Not_equal_f64(t62, t71) then begin
      t78 := Int64($0000000000000001);
      t80 := t78;
    end else begin
      t79 := Int64($0000000000000000);
      t80 := t79;
    end;
    g76 := t80;
  end else begin
  end;
  t81 := g76;
  t82 := Int64($0000000000000001);
  if Not_equal_integer(t81, t82) then begin
    if Not_equal_f64(t63, t72) then begin
      t83 := Int64($0000000000000001);
      t85 := t83;
    end else begin
      t84 := Int64($0000000000000000);
      t85 := t84;
    end;
    g76 := t85;
  end else begin
  end;
  t86 := g76;
  t87 := Int64($0000000000000000);
  if Not_equal_integer(t86, t87) then begin
    t88 := Int64($0000000000000004);
    Print_string_newline(t88);
  end else begin
  end;
  t90 := Int64($4014000000000000);
  if not (Equal_f64(t66, t90)) then begin
    Diagnostic_text('kava: expect failed (line 146, column 1): got ');
    Diagnostic_f64(t66);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t90);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t91 := Int64($4024000000000000);
  t92 := Int64($4034000000000000);
  t93 := Int64($403E000000000000);
  t94 := Int64($4034000000000000);
  if not (Equal_f64(t92, t94)) then begin
    Diagnostic_text('kava: expect failed (line 147, column 1): got ');
    Diagnostic_f64(t92);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t94);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t105 := Int64($4024000000000000);
  t106 := Add_f64(t65, t105);
  g21 := t61;
  g22 := t62;
  g23 := t63;
  g24 := t64;
  g25 := t106;
  g26 := t66;
  if Not_equal_f64(t61, t61) then begin
    t113 := Int64($0000000000000001);
    t115 := t113;
  end else begin
    t114 := Int64($0000000000000000);
    t115 := t114;
  end;
  g77 := t115;
  t117 := Int64($0000000000000001);
  if Not_equal_integer(t115, t117) then begin
    if Not_equal_f64(t62, t62) then begin
      t118 := Int64($0000000000000001);
      t120 := t118;
    end else begin
      t119 := Int64($0000000000000000);
      t120 := t119;
    end;
    g77 := t120;
  end else begin
  end;
  t121 := g77;
  t122 := Int64($0000000000000001);
  if Not_equal_integer(t121, t122) then begin
    if Not_equal_f64(t63, t63) then begin
      t123 := Int64($0000000000000001);
      t125 := t123;
    end else begin
      t124 := Int64($0000000000000000);
      t125 := t124;
    end;
    g77 := t125;
  end else begin
  end;
  t126 := g77;
  t127 := Int64($0000000000000000);
  if Not_equal_integer(t126, t127) then begin
    t128 := Int64($0000000000000001);
    t172 := t128;
  end else begin
    if Equal_f64(t61, t61) then begin
      t141 := Int64($0000000000000001);
      t143 := t141;
    end else begin
      t142 := Int64($0000000000000000);
      t143 := t142;
    end;
    g79 := t143;
    t145 := Int64($0000000000000000);
    if Not_equal_integer(t143, t145) then begin
      if Equal_f64(t62, t62) then begin
        t146 := Int64($0000000000000001);
        t148 := t146;
      end else begin
        t147 := Int64($0000000000000000);
        t148 := t147;
      end;
      g79 := t148;
    end else begin
    end;
    t149 := g79;
    t150 := Int64($0000000000000000);
    if Not_equal_integer(t149, t150) then begin
      if Equal_f64(t63, t63) then begin
        t151 := Int64($0000000000000001);
        t153 := t151;
      end else begin
        t152 := Int64($0000000000000000);
        t153 := t152;
      end;
      g79 := t153;
    end else begin
    end;
    t154 := g79;
    g78 := t154;
    t156 := Int64($0000000000000000);
    if Not_equal_integer(t154, t156) then begin
      if Equal_f64(t64, t64) then begin
        t157 := Int64($0000000000000001);
        t159 := t157;
      end else begin
        t158 := Int64($0000000000000000);
        t159 := t158;
      end;
      g80 := t159;
      t161 := Int64($0000000000000000);
      if Not_equal_integer(t159, t161) then begin
        if Equal_f64(t65, t106) then begin
          t162 := Int64($0000000000000001);
          t164 := t162;
        end else begin
          t163 := Int64($0000000000000000);
          t164 := t163;
        end;
        g80 := t164;
      end else begin
      end;
      t165 := g80;
      t166 := Int64($0000000000000000);
      if Not_equal_integer(t165, t166) then begin
        if Equal_f64(t66, t66) then begin
          t167 := Int64($0000000000000001);
          t169 := t167;
        end else begin
          t168 := Int64($0000000000000000);
          t169 := t168;
        end;
        g80 := t169;
      end else begin
      end;
      t170 := g80;
      g78 := t170;
    end else begin
    end;
    t171 := g78;
    t172 := t171;
  end;
  t173 := Int64($0000000000000000);
  if Not_equal_integer(t172, t173) then begin
    t174 := Int64($0000000000000005);
    Print_string_newline(t174);
  end else begin
  end;
  t176 := Int64($4008000000000000);
  if not (Equal_f64(t64, t176)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_f64(t64);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t176);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t178 := Int64($402C000000000000);
  if not (Equal_f64(t106, t178)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_f64(t106);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t178);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t180 := Int64($4014000000000000);
  if not (Equal_f64(t66, t180)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_f64(t66);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t180);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t106);
  t182 := Int64($000000000000000A);
  g27 := t182;
  t183 := Int64($0000000000000014);
  g28 := t183;
  t184 := Int64($000000000000001E);
  g29 := t184;
  t186 := Int64($4008000000000000);
  t187 := f0(t184, t186);
  t188 := g27;
  t189 := Int64($3FF0000000000000);
  t190 := f0(t188, t189);
  t191 := g28;
  t192 := Int64($4000000000000000);
  t193 := f0(t191, t192);
  g30 := t190;
  g31 := t193;
  g32 := t187;
  t195 := Int64($3FF0000000000000);
  if not (Equal_f64(t190, t195)) then begin
    Diagnostic_text('kava: expect failed (line 170, column 1): got ');
    Diagnostic_f64(t190);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t195);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t197 := Int64($4000000000000000);
  if not (Equal_f64(t193, t197)) then begin
    Diagnostic_text('kava: expect failed (line 171, column 1): got ');
    Diagnostic_f64(t193);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t197);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t199 := Int64($4008000000000000);
  if not (Equal_f64(t187, t199)) then begin
    Diagnostic_text('kava: expect failed (line 172, column 1): got ');
    Diagnostic_f64(t187);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t199);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t200 := Int64($0000000000000028);
  g33 := t200;
  t201 := Int64($0000000000000032);
  g34 := t201;
  t202 := Int64($000000000000003C);
  g35 := t202;
  f1(t200, t190, t193, t187, t207, t208, t209);
  t210 := g35;
  t211 := Int64($4018000000000000);
  t212 := f0(t210, t211);
  t213 := g34;
  t214 := Int64($4010000000000000);
  t215 := f0(t213, t214);
  g36 := t215;
  g37 := t208;
  g38 := t212;
  t217 := Int64($4010000000000000);
  if not (Equal_f64(t215, t217)) then begin
    Diagnostic_text('kava: expect failed (line 182, column 1): got ');
    Diagnostic_f64(t215);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t217);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t219 := Int64($4000000000000000);
  if not (Equal_f64(t208, t219)) then begin
    Diagnostic_text('kava: expect failed (line 183, column 1): got ');
    Diagnostic_f64(t208);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t219);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t221 := Int64($4018000000000000);
  if not (Equal_f64(t212, t221)) then begin
    Diagnostic_text('kava: expect failed (line 184, column 1): got ');
    Diagnostic_f64(t212);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t221);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t222 := Length(Int64($0000000000000000));
  t223 := Int64($0000000000000006);
  if not (Equal_integer(t222, t223)) then begin
    Diagnostic_text('kava: expect failed (line 185, column 1): got ');
    Diagnostic_signed(t222);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t223);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t224 := Int64($0000000000000000);
  t225 := Index(Int64($0000000000000000), t224, 'kava: index out of bounds'#10, 1);
  t226 := Int64($000000000000001E);
  if not (Equal_integer(t225, t226)) then begin
    Diagnostic_text('kava: expect failed (line 186, column 1): got ');
    Diagnostic_signed(t225);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t226);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t227 := Int64($0000000000000001);
  t228 := Index(Int64($0000000000000000), t227, 'kava: index out of bounds'#10, 1);
  t229 := Int64($000000000000000A);
  if not (Equal_integer(t228, t229)) then begin
    Diagnostic_text('kava: expect failed (line 187, column 1): got ');
    Diagnostic_signed(t228);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t229);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t230 := Int64($0000000000000002);
  t231 := Index(Int64($0000000000000000), t230, 'kava: index out of bounds'#10, 1);
  t232 := Int64($0000000000000014);
  if not (Equal_integer(t231, t232)) then begin
    Diagnostic_text('kava: expect failed (line 188, column 1): got ');
    Diagnostic_signed(t231);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t232);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t233 := Int64($0000000000000003);
  t234 := Index(Int64($0000000000000000), t233, 'kava: index out of bounds'#10, 1);
  t235 := Int64($0000000000000028);
  if not (Equal_integer(t234, t235)) then begin
    Diagnostic_text('kava: expect failed (line 189, column 1): got ');
    Diagnostic_signed(t234);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t235);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t236 := Int64($0000000000000004);
  t237 := Index(Int64($0000000000000000), t236, 'kava: index out of bounds'#10, 1);
  t238 := Int64($000000000000003C);
  if not (Equal_integer(t237, t238)) then begin
    Diagnostic_text('kava: expect failed (line 190, column 1): got ');
    Diagnostic_signed(t237);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t238);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t239 := Int64($0000000000000005);
  t240 := Index(Int64($0000000000000000), t239, 'kava: index out of bounds'#10, 1);
  t241 := Int64($0000000000000032);
  if not (Equal_integer(t240, t241)) then begin
    Diagnostic_text('kava: expect failed (line 191, column 1): got ');
    Diagnostic_signed(t240);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t241);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t242 := Length(Int64($0000000000000000));
  Print_signed_newline(t242);
  t243 := Int64($0000000000000001);
  g39 := t243;
  t244 := Int64($0000000000000000);
  g40 := t244;
  t246 := g9;
  t247 := g10;
  t248 := g11;
  t249 := g12;
  t250 := g13;
  t251 := g14;
  f6(t244, t246, t247, t248, t249, t250, t251, t252, t253, t254);
  g41 := t252;
  g42 := t253;
  g43 := t254;
  t258 := g12;
  t259 := g13;
  t260 := g14;
  if Not_equal_f64(t252, t258) then begin
    t261 := Int64($0000000000000001);
    t263 := t261;
  end else begin
    t262 := Int64($0000000000000000);
    t263 := t262;
  end;
  g81 := t263;
  t265 := Int64($0000000000000001);
  if Not_equal_integer(t263, t265) then begin
    if Not_equal_f64(t253, t259) then begin
      t266 := Int64($0000000000000001);
      t268 := t266;
    end else begin
      t267 := Int64($0000000000000000);
      t268 := t267;
    end;
    g81 := t268;
  end else begin
  end;
  t269 := g81;
  t270 := Int64($0000000000000001);
  if Not_equal_integer(t269, t270) then begin
    if Not_equal_f64(t254, t260) then begin
      t271 := Int64($0000000000000001);
      t273 := t271;
    end else begin
      t272 := Int64($0000000000000000);
      t273 := t272;
    end;
    g81 := t273;
  end else begin
  end;
  t274 := g81;
  t275 := Int64($0000000000000000);
  if Not_equal_integer(t274, t275) then begin
    t276 := Int64($0000000000000006);
    Print_string_newline(t276);
  end else begin
  end;
  t277 := g39;
  t278 := Int64($0000000000000001);
  if Equal_integer(t277, t278) then begin
    t279 := g36;
    t280 := g37;
    t281 := g38;
    g82 := t279;
    g83 := t280;
    g84 := t281;
  end else begin
    t282 := g9;
    t283 := g10;
    t284 := g11;
    g82 := t282;
    g83 := t283;
    g84 := t284;
  end;
  t285 := g82;
  t286 := g83;
  t287 := g84;
  g44 := t285;
  g45 := t286;
  g46 := t287;
  t291 := g36;
  t292 := g37;
  t293 := g38;
  if Not_equal_f64(t285, t291) then begin
    t294 := Int64($0000000000000001);
    t296 := t294;
  end else begin
    t295 := Int64($0000000000000000);
    t296 := t295;
  end;
  g85 := t296;
  t298 := Int64($0000000000000001);
  if Not_equal_integer(t296, t298) then begin
    if Not_equal_f64(t286, t292) then begin
      t299 := Int64($0000000000000001);
      t301 := t299;
    end else begin
      t300 := Int64($0000000000000000);
      t301 := t300;
    end;
    g85 := t301;
  end else begin
  end;
  t302 := g85;
  t303 := Int64($0000000000000001);
  if Not_equal_integer(t302, t303) then begin
    if Not_equal_f64(t287, t293) then begin
      t304 := Int64($0000000000000001);
      t306 := t304;
    end else begin
      t305 := Int64($0000000000000000);
      t306 := t305;
    end;
    g85 := t306;
  end else begin
  end;
  t307 := g85;
  t308 := Int64($0000000000000000);
  if Not_equal_integer(t307, t308) then begin
    t309 := Int64($0000000000000007);
    Print_string_newline(t309);
  end else begin
  end;
  t310 := g40;
  t311 := Int64($0000000000000001);
  if Equal_integer(t310, t311) then begin
    t312 := g9;
    t313 := g10;
    t314 := g11;
    g86 := t312;
    g87 := t313;
    g88 := t314;
  end else begin
    t315 := g12;
    t316 := g13;
    t317 := g14;
    g86 := t315;
    g87 := t316;
    g88 := t317;
  end;
  t318 := g86;
  t319 := g87;
  t320 := g88;
  t321 := Int64($3FF0000000000000);
  if not (Equal_f64(t320, t321)) then begin
    Diagnostic_text('kava: expect failed (line 205, column 1): got ');
    Diagnostic_f64(t320);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t321);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t322 := g9;
  t323 := g10;
  t324 := g11;
  g47 := t322;
  g48 := t323;
  g49 := t324;
  t325 := Int64($3FF8000000000000);
  t326 := Int64($4004000000000000);
  t327 := Int64($BFE0000000000000);
  g50 := t325;
  g51 := t326;
  g52 := t327;
  t328 := Int64($0000000000000004);
  g53 := t328;
  t329 := Int64($0000000000000000);
  g54 := t329;
  g89 := t328;
  while True do begin
    t331 := g54;
    t332 := g89;
    if not (Less_signed(t331, t332)) then Break;
    t333 := g47;
    t334 := g48;
    t335 := g49;
    t336 := g50;
    t337 := g51;
    t338 := g52;
    f5(t333, t334, t335, t336, t337, t338, t339, t340, t341);
    g47 := t339;
    g48 := t340;
    g49 := t341;
    t342 := g54;
    t343 := Int64($0000000000000001);
    t344 := Add_i64(t342, t343, 'kava: i64 overflow'#10, 1);
    g54 := t344;
  end;
  t345 := g47;
  t346 := g48;
  t347 := g49;
  t348 := Int64($4018000000000000);
  t349 := Int64($4024000000000000);
  t350 := Int64($C000000000000000);
  if Not_equal_f64(t345, t348) then begin
    t351 := Int64($0000000000000001);
    t353 := t351;
  end else begin
    t352 := Int64($0000000000000000);
    t353 := t352;
  end;
  g90 := t353;
  t355 := Int64($0000000000000001);
  if Not_equal_integer(t353, t355) then begin
    if Not_equal_f64(t346, t349) then begin
      t356 := Int64($0000000000000001);
      t358 := t356;
    end else begin
      t357 := Int64($0000000000000000);
      t358 := t357;
    end;
    g90 := t358;
  end else begin
  end;
  t359 := g90;
  t360 := Int64($0000000000000001);
  if Not_equal_integer(t359, t360) then begin
    if Not_equal_f64(t347, t350) then begin
      t361 := Int64($0000000000000001);
      t363 := t361;
    end else begin
      t362 := Int64($0000000000000000);
      t363 := t362;
    end;
    g90 := t363;
  end else begin
  end;
  t364 := g90;
  t365 := Int64($0000000000000000);
  if Not_equal_integer(t364, t365) then begin
    t366 := Int64($0000000000000008);
    Print_string_newline(t366);
  end else begin
  end;
  t367 := g47;
  Print_f64_newline(t367);
  t368 := g48;
  Print_f64_newline(t368);
  t369 := g49;
  Print_f64_newline(t369);
  t370 := g53;
  t371 := g9;
  t372 := g10;
  t373 := g11;
  t374 := g50;
  t375 := g51;
  t376 := g52;
  f7(t370, t371, t372, t373, t374, t375, t376, t377, t378, t379);
  g55 := t377;
  g56 := t378;
  g57 := t379;
  t383 := g47;
  t384 := g48;
  t385 := g49;
  if Not_equal_f64(t377, t383) then begin
    t386 := Int64($0000000000000001);
    t388 := t386;
  end else begin
    t387 := Int64($0000000000000000);
    t388 := t387;
  end;
  g91 := t388;
  t390 := Int64($0000000000000001);
  if Not_equal_integer(t388, t390) then begin
    if Not_equal_f64(t378, t384) then begin
      t391 := Int64($0000000000000001);
      t393 := t391;
    end else begin
      t392 := Int64($0000000000000000);
      t393 := t392;
    end;
    g91 := t393;
  end else begin
  end;
  t394 := g91;
  t395 := Int64($0000000000000001);
  if Not_equal_integer(t394, t395) then begin
    if Not_equal_f64(t379, t385) then begin
      t396 := Int64($0000000000000001);
      t398 := t396;
    end else begin
      t397 := Int64($0000000000000000);
      t398 := t397;
    end;
    g91 := t398;
  end else begin
  end;
  t399 := g91;
  t400 := Int64($0000000000000000);
  if Not_equal_integer(t399, t400) then begin
    t401 := Int64($0000000000000009);
    Print_string_newline(t401);
  end else begin
  end;
  t402 := g53;
  t403 := g9;
  t404 := g10;
  t405 := g11;
  t406 := g50;
  t407 := g51;
  t408 := g52;
  t409 := g27;
  t410 := Int64($3FD0000000000000);
  t411 := f9(t402, t403, t404, t405, t406, t407, t408, t409, t410);
  g58 := t411;
  t413 := Int64($4034400000000000);
  if not (Equal_f64(t411, t413)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_f64(t411);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t413);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t411);
  t415 := Int64($0000000000000003);
  g59 := t415;
  t416 := Int64($000000000000000A);
  t417 := Int64($0000000000000000);
  t418 := Int64($0000000000000001);
  t419 := Int64($4000000000000000);
  t420 := Int64($0000000000000005);
  g60 := t416;
  g61 := t417;
  g62 := t418;
  g63 := t419;
  g64 := t420;
  f8(t415, t416, t417, t418, t419, t420, t427, t428, t429, t430, t431);
  g65 := t427;
  g66 := t428;
  g67 := t429;
  g68 := t430;
  g69 := t431;
  t433 := Int64($000000000000000B);
  if not (Equal_string(t427, t433)) then begin
    Diagnostic_text('kava: expect failed (line 240, column 1): got ');
    Diagnostic_string(t427);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t433);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t435 := Int64($0000000000000001);
  if not (Equal_integer(t428, t435)) then begin
    Diagnostic_text('kava: expect failed (line 241, column 1): got ');
    case t428 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(', expected == ');
    case t435 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t437 := Int64($0000000000000007);
  if not (Equal_integer(t429, t437)) then begin
    Diagnostic_text('kava: expect failed (line 242, column 1): got ');
    Diagnostic_signed(t429);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t437);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t439 := Int64($400C000000000000);
  if not (Equal_f64(t430, t439)) then begin
    Diagnostic_text('kava: expect failed (line 243, column 1): got ');
    Diagnostic_f64(t430);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t439);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t441 := Int64($0000000000000008);
  if not (Equal_integer(t431, t441)) then begin
    Diagnostic_text('kava: expect failed (line 244, column 1): got ');
    Diagnostic_unsigned(t431);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t441);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t447 := g60;
  t448 := g61;
  t449 := g62;
  t450 := g63;
  t451 := g64;
  if Equal_string(t427, t447) then begin
    t452 := Int64($0000000000000001);
    t454 := t452;
  end else begin
    t453 := Int64($0000000000000000);
    t454 := t453;
  end;
  g92 := t454;
  t456 := Int64($0000000000000000);
  if Not_equal_integer(t454, t456) then begin
    if Equal_integer(t428, t448) then begin
      t457 := Int64($0000000000000001);
      t459 := t457;
    end else begin
      t458 := Int64($0000000000000000);
      t459 := t458;
    end;
    g92 := t459;
  end else begin
  end;
  t460 := g92;
  t461 := Int64($0000000000000000);
  if Not_equal_integer(t460, t461) then begin
    if Equal_integer(t429, t449) then begin
      t462 := Int64($0000000000000001);
      t464 := t462;
    end else begin
      t463 := Int64($0000000000000000);
      t464 := t463;
    end;
    g92 := t464;
  end else begin
  end;
  t465 := g92;
  t466 := Int64($0000000000000000);
  if Not_equal_integer(t465, t466) then begin
    if Equal_f64(t430, t450) then begin
      t467 := Int64($0000000000000001);
      t469 := t467;
    end else begin
      t468 := Int64($0000000000000000);
      t469 := t468;
    end;
    g92 := t469;
  end else begin
  end;
  t470 := g92;
  t471 := Int64($0000000000000000);
  if Not_equal_integer(t470, t471) then begin
    if Equal_integer(t431, t451) then begin
      t472 := Int64($0000000000000001);
      t474 := t472;
    end else begin
      t473 := Int64($0000000000000000);
      t474 := t473;
    end;
    g92 := t474;
  end else begin
  end;
  t475 := g92;
  t476 := Int64($0000000000000000);
  if Not_equal_integer(t475, t476) then begin
    t477 := Int64($000000000000000C);
    Print_string_newline(t477);
  end else begin
  end;
  Print_string_newline(t427);
  case t428 of
    0: WriteLn('TagKind.Alpha');
    1: WriteLn('TagKind.Beta');
  end;
  Print_signed_newline(t429);
  Print_f64_newline(t430);
  Print_unsigned_newline(t431);
  t483 := Int64($0000000000000000);
  g70 := t483;
  t486 := Divide_f64(t483, t483);
  g71 := t486;
  t487 := Int64($3FF0000000000000);
  t489 := Int64($4008000000000000);
  g72 := t487;
  g73 := t486;
  g74 := t489;
  if Equal_f64(t487, t487) then begin
    t496 := Int64($0000000000000001);
    t498 := t496;
  end else begin
    t497 := Int64($0000000000000000);
    t498 := t497;
  end;
  g93 := t498;
  t500 := Int64($0000000000000000);
  if Not_equal_integer(t498, t500) then begin
    if Equal_f64(t486, t486) then begin
      t501 := Int64($0000000000000001);
      t503 := t501;
    end else begin
      t502 := Int64($0000000000000000);
      t503 := t502;
    end;
    g93 := t503;
  end else begin
  end;
  t504 := g93;
  t505 := Int64($0000000000000000);
  if Not_equal_integer(t504, t505) then begin
    if Equal_f64(t489, t489) then begin
      t506 := Int64($0000000000000001);
      t508 := t506;
    end else begin
      t507 := Int64($0000000000000000);
      t508 := t507;
    end;
    g93 := t508;
  end else begin
  end;
  t509 := g93;
  t510 := Int64($0000000000000000);
  if Not_equal_integer(t509, t510) then begin
    t511 := Int64($000000000000000D);
    Print_string_newline(t511);
  end else begin
    t512 := Int64($000000000000000E);
    Print_string_newline(t512);
  end;
  if Not_equal_f64(t487, t487) then begin
    t519 := Int64($0000000000000001);
    t521 := t519;
  end else begin
    t520 := Int64($0000000000000000);
    t521 := t520;
  end;
  g94 := t521;
  t523 := Int64($0000000000000001);
  if Not_equal_integer(t521, t523) then begin
    if Not_equal_f64(t486, t486) then begin
      t524 := Int64($0000000000000001);
      t526 := t524;
    end else begin
      t525 := Int64($0000000000000000);
      t526 := t525;
    end;
    g94 := t526;
  end else begin
  end;
  t527 := g94;
  t528 := Int64($0000000000000001);
  if Not_equal_integer(t527, t528) then begin
    if Not_equal_f64(t489, t489) then begin
      t529 := Int64($0000000000000001);
      t531 := t529;
    end else begin
      t530 := Int64($0000000000000000);
      t531 := t530;
    end;
    g94 := t531;
  end else begin
  end;
  t532 := g94;
  t533 := Int64($0000000000000000);
  if Not_equal_integer(t532, t533) then begin
    t534 := Int64($000000000000000F);
    Print_string_newline(t534);
  end else begin
    t535 := Int64($0000000000000010);
    Print_string_newline(t535);
  end;
  if Not_equal_f64(t487, t487) then begin
    t542 := Int64($0000000000000001);
    t544 := t542;
  end else begin
    t543 := Int64($0000000000000000);
    t544 := t543;
  end;
  g95 := t544;
  t546 := Int64($0000000000000001);
  if Not_equal_integer(t544, t546) then begin
    if Not_equal_f64(t486, t486) then begin
      t547 := Int64($0000000000000001);
      t549 := t547;
    end else begin
      t548 := Int64($0000000000000000);
      t549 := t548;
    end;
    g95 := t549;
  end else begin
  end;
  t550 := g95;
  t551 := Int64($0000000000000001);
  if Not_equal_integer(t550, t551) then begin
    if Not_equal_f64(t489, t489) then begin
      t552 := Int64($0000000000000001);
      t554 := t552;
    end else begin
      t553 := Int64($0000000000000000);
      t554 := t553;
    end;
    g95 := t554;
  end else begin
  end;
  t555 := g95;
  t556 := Int64($0000000000000000);
  if Not_equal_integer(t555, t556) then begin
    t557 := Int64($0000000000000011);
    Print_string_newline(t557);
  end else begin
    t558 := Int64($0000000000000012);
    Print_string_newline(t558);
  end;
  if Equal_f64(t487, t487) then begin
    t565 := Int64($0000000000000001);
    t567 := t565;
  end else begin
    t566 := Int64($0000000000000000);
    t567 := t566;
  end;
  g96 := t567;
  t569 := Int64($0000000000000000);
  if Not_equal_integer(t567, t569) then begin
    if Equal_f64(t486, t486) then begin
      t570 := Int64($0000000000000001);
      t572 := t570;
    end else begin
      t571 := Int64($0000000000000000);
      t572 := t571;
    end;
    g96 := t572;
  end else begin
  end;
  t573 := g96;
  t574 := Int64($0000000000000000);
  if Not_equal_integer(t573, t574) then begin
    if Equal_f64(t489, t489) then begin
      t575 := Int64($0000000000000001);
      t577 := t575;
    end else begin
      t576 := Int64($0000000000000000);
      t577 := t576;
    end;
    g96 := t577;
  end else begin
  end;
  t578 := g96;
  t579 := Int64($0000000000000000);
  if Not_equal_integer(t578, t579) then begin
    t580 := Int64($0000000000000013);
    Print_string_newline(t580);
  end else begin
    t581 := Int64($0000000000000014);
    Print_string_newline(t581);
  end;
end.
