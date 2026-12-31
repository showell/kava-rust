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
    t12 := Int64($4034000000000000);
    if Equal_f64(t6, t12) then begin
      t13 := Int64($0000000000000001);
      t15 := t13;
    end else begin
      t14 := Int64($0000000000000000);
      t15 := t14;
    end;
    t17 := t15;
  end else begin
    t16 := Int64($0000000000000000);
    t17 := t16;
  end;
  t18 := Int64($0000000000000000);
  if Not_equal_integer(t17, t18) then begin
    t19 := g2;
    t20 := g3;
    if Not_equal_f64(t19, t20) then begin
      t21 := Int64($0000000000000001);
      t23 := t21;
    end else begin
      t22 := Int64($0000000000000000);
      t23 := t22;
    end;
    t25 := t23;
  end else begin
    t24 := Int64($0000000000000000);
    t25 := t24;
  end;
  t26 := Int64($0000000000000000);
  if Not_equal_integer(t25, t26) then begin
    Print_f64_newline(t6);
  end else begin
  end;
  t28 := Int64($0000000000000002);
  g5 := t28;
  t30 := f3(t28);
  g6 := t30;
  t32 := Int64($0000000000000003);
  if Equal_string(t30, t32) then begin
    t33 := g5;
    if Not_equal_string(t33, t30) then begin
      t35 := Int64($0000000000000001);
      t37 := t35;
    end else begin
      t36 := Int64($0000000000000000);
      t37 := t36;
    end;
    t39 := t37;
  end else begin
    t38 := Int64($0000000000000000);
    t39 := t38;
  end;
  t40 := Int64($0000000000000000);
  if Not_equal_integer(t39, t40) then begin
    t42 := String_length(t30);
    t43 := Int64($0000000000000003);
    if not (Equal_integer(t42, t43)) then begin
      Diagnostic_text('kava: expect failed (line 127, column 3): got ');
      Diagnostic_signed(t42);
      Diagnostic_text(', expected == ');
      Diagnostic_signed(t43);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    Print_string_newline(t30);
  end else begin
  end;
  t45 := Int64($4008000000000000);
  t46 := Int64($4023000000000000);
  g7 := t45;
  g8 := t46;
  t48 := Int64($4023000000000000);
  if not (Equal_f64(t46, t48)) then begin
    Diagnostic_text('kava: expect failed (line 133, column 1): got ');
    Diagnostic_f64(t46);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t48);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t46);
  t50 := Int64($0000000000000000);
  f4(t50, t51, t52, t53);
  g9 := t51;
  g10 := t52;
  g11 := t53;
  t54 := Int64($3FF0000000000000);
  f4(t54, t55, t56, t57);
  g12 := t55;
  g13 := t56;
  g14 := t57;
  t58 := g9;
  t59 := g10;
  t60 := g11;
  t61 := Int64($4008000000000000);
  t62 := Int64($4010000000000000);
  t63 := Int64($4014000000000000);
  g15 := t58;
  g16 := t59;
  g17 := t60;
  g18 := t61;
  g19 := t62;
  g20 := t63;
  t67 := g9;
  t68 := g10;
  t69 := g11;
  if Not_equal_f64(t58, t67) then begin
    t70 := Int64($0000000000000001);
    t72 := t70;
  end else begin
    t71 := Int64($0000000000000000);
    t72 := t71;
  end;
  g75 := t72;
  t74 := Int64($0000000000000001);
  if Not_equal_integer(t72, t74) then begin
    if Not_equal_f64(t59, t68) then begin
      t75 := Int64($0000000000000001);
      t77 := t75;
    end else begin
      t76 := Int64($0000000000000000);
      t77 := t76;
    end;
    g75 := t77;
  end else begin
  end;
  t78 := g75;
  t79 := Int64($0000000000000001);
  if Not_equal_integer(t78, t79) then begin
    if Not_equal_f64(t60, t69) then begin
      t80 := Int64($0000000000000001);
      t82 := t80;
    end else begin
      t81 := Int64($0000000000000000);
      t82 := t81;
    end;
    g75 := t82;
  end else begin
  end;
  t83 := g75;
  t84 := Int64($0000000000000000);
  if Not_equal_integer(t83, t84) then begin
    t85 := Int64($0000000000000004);
    Print_string_newline(t85);
  end else begin
  end;
  t87 := Int64($4014000000000000);
  if not (Equal_f64(t63, t87)) then begin
    Diagnostic_text('kava: expect failed (line 146, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t87);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t88 := Int64($4024000000000000);
  t89 := Int64($4034000000000000);
  t90 := Int64($403E000000000000);
  t91 := Int64($4034000000000000);
  if not (Equal_f64(t89, t91)) then begin
    Diagnostic_text('kava: expect failed (line 147, column 1): got ');
    Diagnostic_f64(t89);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t91);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t102 := Int64($4024000000000000);
  t103 := Add_f64(t62, t102);
  g21 := t58;
  g22 := t59;
  g23 := t60;
  g24 := t61;
  g25 := t103;
  g26 := t63;
  if Not_equal_f64(t58, t58) then begin
    t110 := Int64($0000000000000001);
    t112 := t110;
  end else begin
    t111 := Int64($0000000000000000);
    t112 := t111;
  end;
  g76 := t112;
  t114 := Int64($0000000000000001);
  if Not_equal_integer(t112, t114) then begin
    if Not_equal_f64(t59, t59) then begin
      t115 := Int64($0000000000000001);
      t117 := t115;
    end else begin
      t116 := Int64($0000000000000000);
      t117 := t116;
    end;
    g76 := t117;
  end else begin
  end;
  t118 := g76;
  t119 := Int64($0000000000000001);
  if Not_equal_integer(t118, t119) then begin
    if Not_equal_f64(t60, t60) then begin
      t120 := Int64($0000000000000001);
      t122 := t120;
    end else begin
      t121 := Int64($0000000000000000);
      t122 := t121;
    end;
    g76 := t122;
  end else begin
  end;
  t123 := g76;
  t124 := Int64($0000000000000000);
  if Not_equal_integer(t123, t124) then begin
    t125 := Int64($0000000000000001);
    t169 := t125;
  end else begin
    if Equal_f64(t58, t58) then begin
      t138 := Int64($0000000000000001);
      t140 := t138;
    end else begin
      t139 := Int64($0000000000000000);
      t140 := t139;
    end;
    g78 := t140;
    t142 := Int64($0000000000000000);
    if Not_equal_integer(t140, t142) then begin
      if Equal_f64(t59, t59) then begin
        t143 := Int64($0000000000000001);
        t145 := t143;
      end else begin
        t144 := Int64($0000000000000000);
        t145 := t144;
      end;
      g78 := t145;
    end else begin
    end;
    t146 := g78;
    t147 := Int64($0000000000000000);
    if Not_equal_integer(t146, t147) then begin
      if Equal_f64(t60, t60) then begin
        t148 := Int64($0000000000000001);
        t150 := t148;
      end else begin
        t149 := Int64($0000000000000000);
        t150 := t149;
      end;
      g78 := t150;
    end else begin
    end;
    t151 := g78;
    g77 := t151;
    t153 := Int64($0000000000000000);
    if Not_equal_integer(t151, t153) then begin
      if Equal_f64(t61, t61) then begin
        t154 := Int64($0000000000000001);
        t156 := t154;
      end else begin
        t155 := Int64($0000000000000000);
        t156 := t155;
      end;
      g79 := t156;
      t158 := Int64($0000000000000000);
      if Not_equal_integer(t156, t158) then begin
        if Equal_f64(t62, t103) then begin
          t159 := Int64($0000000000000001);
          t161 := t159;
        end else begin
          t160 := Int64($0000000000000000);
          t161 := t160;
        end;
        g79 := t161;
      end else begin
      end;
      t162 := g79;
      t163 := Int64($0000000000000000);
      if Not_equal_integer(t162, t163) then begin
        if Equal_f64(t63, t63) then begin
          t164 := Int64($0000000000000001);
          t166 := t164;
        end else begin
          t165 := Int64($0000000000000000);
          t166 := t165;
        end;
        g79 := t166;
      end else begin
      end;
      t167 := g79;
      g77 := t167;
    end else begin
    end;
    t168 := g77;
    t169 := t168;
  end;
  t170 := Int64($0000000000000000);
  if Not_equal_integer(t169, t170) then begin
    t171 := Int64($0000000000000005);
    Print_string_newline(t171);
  end else begin
  end;
  t173 := Int64($4008000000000000);
  if not (Equal_f64(t61, t173)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_f64(t61);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t173);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t175 := Int64($402C000000000000);
  if not (Equal_f64(t103, t175)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_f64(t103);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t175);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t177 := Int64($4014000000000000);
  if not (Equal_f64(t63, t177)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t177);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t103);
  t179 := Int64($000000000000000A);
  g27 := t179;
  t180 := Int64($0000000000000014);
  g28 := t180;
  t181 := Int64($000000000000001E);
  g29 := t181;
  t183 := Int64($4008000000000000);
  t184 := f0(t181, t183);
  t185 := g27;
  t186 := Int64($3FF0000000000000);
  t187 := f0(t185, t186);
  t188 := g28;
  t189 := Int64($4000000000000000);
  t190 := f0(t188, t189);
  g30 := t187;
  g31 := t190;
  g32 := t184;
  t192 := Int64($3FF0000000000000);
  if not (Equal_f64(t187, t192)) then begin
    Diagnostic_text('kava: expect failed (line 170, column 1): got ');
    Diagnostic_f64(t187);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t192);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t194 := Int64($4000000000000000);
  if not (Equal_f64(t190, t194)) then begin
    Diagnostic_text('kava: expect failed (line 171, column 1): got ');
    Diagnostic_f64(t190);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t194);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t196 := Int64($4008000000000000);
  if not (Equal_f64(t184, t196)) then begin
    Diagnostic_text('kava: expect failed (line 172, column 1): got ');
    Diagnostic_f64(t184);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t196);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t197 := Int64($0000000000000028);
  g33 := t197;
  t198 := Int64($0000000000000032);
  g34 := t198;
  t199 := Int64($000000000000003C);
  g35 := t199;
  f1(t197, t187, t190, t184, t204, t205, t206);
  t207 := g35;
  t208 := Int64($4018000000000000);
  t209 := f0(t207, t208);
  t210 := g34;
  t211 := Int64($4010000000000000);
  t212 := f0(t210, t211);
  g36 := t212;
  g37 := t205;
  g38 := t209;
  t214 := Int64($4010000000000000);
  if not (Equal_f64(t212, t214)) then begin
    Diagnostic_text('kava: expect failed (line 182, column 1): got ');
    Diagnostic_f64(t212);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t214);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t216 := Int64($4000000000000000);
  if not (Equal_f64(t205, t216)) then begin
    Diagnostic_text('kava: expect failed (line 183, column 1): got ');
    Diagnostic_f64(t205);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t216);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t218 := Int64($4018000000000000);
  if not (Equal_f64(t209, t218)) then begin
    Diagnostic_text('kava: expect failed (line 184, column 1): got ');
    Diagnostic_f64(t209);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t218);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t219 := Length(Int64($0000000000000000));
  t220 := Int64($0000000000000006);
  if not (Equal_integer(t219, t220)) then begin
    Diagnostic_text('kava: expect failed (line 185, column 1): got ');
    Diagnostic_signed(t219);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t220);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t221 := Int64($0000000000000000);
  t222 := Index(Int64($0000000000000000), t221, 'kava: index out of bounds'#10, 1);
  t223 := Int64($000000000000001E);
  if not (Equal_integer(t222, t223)) then begin
    Diagnostic_text('kava: expect failed (line 186, column 1): got ');
    Diagnostic_signed(t222);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t223);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t224 := Int64($0000000000000001);
  t225 := Index(Int64($0000000000000000), t224, 'kava: index out of bounds'#10, 1);
  t226 := Int64($000000000000000A);
  if not (Equal_integer(t225, t226)) then begin
    Diagnostic_text('kava: expect failed (line 187, column 1): got ');
    Diagnostic_signed(t225);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t226);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t227 := Int64($0000000000000002);
  t228 := Index(Int64($0000000000000000), t227, 'kava: index out of bounds'#10, 1);
  t229 := Int64($0000000000000014);
  if not (Equal_integer(t228, t229)) then begin
    Diagnostic_text('kava: expect failed (line 188, column 1): got ');
    Diagnostic_signed(t228);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t229);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t230 := Int64($0000000000000003);
  t231 := Index(Int64($0000000000000000), t230, 'kava: index out of bounds'#10, 1);
  t232 := Int64($0000000000000028);
  if not (Equal_integer(t231, t232)) then begin
    Diagnostic_text('kava: expect failed (line 189, column 1): got ');
    Diagnostic_signed(t231);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t232);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t233 := Int64($0000000000000004);
  t234 := Index(Int64($0000000000000000), t233, 'kava: index out of bounds'#10, 1);
  t235 := Int64($000000000000003C);
  if not (Equal_integer(t234, t235)) then begin
    Diagnostic_text('kava: expect failed (line 190, column 1): got ');
    Diagnostic_signed(t234);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t235);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t236 := Int64($0000000000000005);
  t237 := Index(Int64($0000000000000000), t236, 'kava: index out of bounds'#10, 1);
  t238 := Int64($0000000000000032);
  if not (Equal_integer(t237, t238)) then begin
    Diagnostic_text('kava: expect failed (line 191, column 1): got ');
    Diagnostic_signed(t237);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t238);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t239 := Length(Int64($0000000000000000));
  Print_signed_newline(t239);
  t240 := Int64($0000000000000001);
  g39 := t240;
  t241 := Int64($0000000000000000);
  g40 := t241;
  t243 := g9;
  t244 := g10;
  t245 := g11;
  t246 := g12;
  t247 := g13;
  t248 := g14;
  f6(t241, t243, t244, t245, t246, t247, t248, t249, t250, t251);
  g41 := t249;
  g42 := t250;
  g43 := t251;
  t255 := g12;
  t256 := g13;
  t257 := g14;
  if Not_equal_f64(t249, t255) then begin
    t258 := Int64($0000000000000001);
    t260 := t258;
  end else begin
    t259 := Int64($0000000000000000);
    t260 := t259;
  end;
  g80 := t260;
  t262 := Int64($0000000000000001);
  if Not_equal_integer(t260, t262) then begin
    if Not_equal_f64(t250, t256) then begin
      t263 := Int64($0000000000000001);
      t265 := t263;
    end else begin
      t264 := Int64($0000000000000000);
      t265 := t264;
    end;
    g80 := t265;
  end else begin
  end;
  t266 := g80;
  t267 := Int64($0000000000000001);
  if Not_equal_integer(t266, t267) then begin
    if Not_equal_f64(t251, t257) then begin
      t268 := Int64($0000000000000001);
      t270 := t268;
    end else begin
      t269 := Int64($0000000000000000);
      t270 := t269;
    end;
    g80 := t270;
  end else begin
  end;
  t271 := g80;
  t272 := Int64($0000000000000000);
  if Not_equal_integer(t271, t272) then begin
    t273 := Int64($0000000000000006);
    Print_string_newline(t273);
  end else begin
  end;
  t274 := g39;
  t275 := Int64($0000000000000001);
  if Equal_integer(t274, t275) then begin
    t276 := g36;
    t277 := g37;
    t278 := g38;
    g81 := t276;
    g82 := t277;
    g83 := t278;
  end else begin
    t279 := g9;
    t280 := g10;
    t281 := g11;
    g81 := t279;
    g82 := t280;
    g83 := t281;
  end;
  t282 := g81;
  t283 := g82;
  t284 := g83;
  g44 := t282;
  g45 := t283;
  g46 := t284;
  t288 := g36;
  t289 := g37;
  t290 := g38;
  if Not_equal_f64(t282, t288) then begin
    t291 := Int64($0000000000000001);
    t293 := t291;
  end else begin
    t292 := Int64($0000000000000000);
    t293 := t292;
  end;
  g84 := t293;
  t295 := Int64($0000000000000001);
  if Not_equal_integer(t293, t295) then begin
    if Not_equal_f64(t283, t289) then begin
      t296 := Int64($0000000000000001);
      t298 := t296;
    end else begin
      t297 := Int64($0000000000000000);
      t298 := t297;
    end;
    g84 := t298;
  end else begin
  end;
  t299 := g84;
  t300 := Int64($0000000000000001);
  if Not_equal_integer(t299, t300) then begin
    if Not_equal_f64(t284, t290) then begin
      t301 := Int64($0000000000000001);
      t303 := t301;
    end else begin
      t302 := Int64($0000000000000000);
      t303 := t302;
    end;
    g84 := t303;
  end else begin
  end;
  t304 := g84;
  t305 := Int64($0000000000000000);
  if Not_equal_integer(t304, t305) then begin
    t306 := Int64($0000000000000007);
    Print_string_newline(t306);
  end else begin
  end;
  t307 := g40;
  t308 := Int64($0000000000000001);
  if Equal_integer(t307, t308) then begin
    t309 := g9;
    t310 := g10;
    t311 := g11;
    g85 := t309;
    g86 := t310;
    g87 := t311;
  end else begin
    t312 := g12;
    t313 := g13;
    t314 := g14;
    g85 := t312;
    g86 := t313;
    g87 := t314;
  end;
  t315 := g85;
  t316 := g86;
  t317 := g87;
  t318 := Int64($3FF0000000000000);
  if not (Equal_f64(t317, t318)) then begin
    Diagnostic_text('kava: expect failed (line 205, column 1): got ');
    Diagnostic_f64(t317);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t318);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t319 := g9;
  t320 := g10;
  t321 := g11;
  g47 := t319;
  g48 := t320;
  g49 := t321;
  t322 := Int64($3FF8000000000000);
  t323 := Int64($4004000000000000);
  t324 := Int64($BFE0000000000000);
  g50 := t322;
  g51 := t323;
  g52 := t324;
  t325 := Int64($0000000000000004);
  g53 := t325;
  t326 := Int64($0000000000000000);
  g54 := t326;
  g88 := t325;
  while True do begin
    t328 := g54;
    t329 := g88;
    if not (Less_signed(t328, t329)) then Break;
    t330 := g47;
    t331 := g48;
    t332 := g49;
    t333 := g50;
    t334 := g51;
    t335 := g52;
    f5(t330, t331, t332, t333, t334, t335, t336, t337, t338);
    g47 := t336;
    g48 := t337;
    g49 := t338;
    t339 := g54;
    t340 := Int64($0000000000000001);
    t341 := Add_i64(t339, t340, 'kava: i64 overflow'#10, 1);
    g54 := t341;
  end;
  t342 := g47;
  t343 := g48;
  t344 := g49;
  t345 := Int64($4018000000000000);
  t346 := Int64($4024000000000000);
  t347 := Int64($C000000000000000);
  if Not_equal_f64(t342, t345) then begin
    t348 := Int64($0000000000000001);
    t350 := t348;
  end else begin
    t349 := Int64($0000000000000000);
    t350 := t349;
  end;
  g89 := t350;
  t352 := Int64($0000000000000001);
  if Not_equal_integer(t350, t352) then begin
    if Not_equal_f64(t343, t346) then begin
      t353 := Int64($0000000000000001);
      t355 := t353;
    end else begin
      t354 := Int64($0000000000000000);
      t355 := t354;
    end;
    g89 := t355;
  end else begin
  end;
  t356 := g89;
  t357 := Int64($0000000000000001);
  if Not_equal_integer(t356, t357) then begin
    if Not_equal_f64(t344, t347) then begin
      t358 := Int64($0000000000000001);
      t360 := t358;
    end else begin
      t359 := Int64($0000000000000000);
      t360 := t359;
    end;
    g89 := t360;
  end else begin
  end;
  t361 := g89;
  t362 := Int64($0000000000000000);
  if Not_equal_integer(t361, t362) then begin
    t363 := Int64($0000000000000008);
    Print_string_newline(t363);
  end else begin
  end;
  t364 := g47;
  Print_f64_newline(t364);
  t365 := g48;
  Print_f64_newline(t365);
  t366 := g49;
  Print_f64_newline(t366);
  t367 := g53;
  t368 := g9;
  t369 := g10;
  t370 := g11;
  t371 := g50;
  t372 := g51;
  t373 := g52;
  f7(t367, t368, t369, t370, t371, t372, t373, t374, t375, t376);
  g55 := t374;
  g56 := t375;
  g57 := t376;
  t380 := g47;
  t381 := g48;
  t382 := g49;
  if Not_equal_f64(t374, t380) then begin
    t383 := Int64($0000000000000001);
    t385 := t383;
  end else begin
    t384 := Int64($0000000000000000);
    t385 := t384;
  end;
  g90 := t385;
  t387 := Int64($0000000000000001);
  if Not_equal_integer(t385, t387) then begin
    if Not_equal_f64(t375, t381) then begin
      t388 := Int64($0000000000000001);
      t390 := t388;
    end else begin
      t389 := Int64($0000000000000000);
      t390 := t389;
    end;
    g90 := t390;
  end else begin
  end;
  t391 := g90;
  t392 := Int64($0000000000000001);
  if Not_equal_integer(t391, t392) then begin
    if Not_equal_f64(t376, t382) then begin
      t393 := Int64($0000000000000001);
      t395 := t393;
    end else begin
      t394 := Int64($0000000000000000);
      t395 := t394;
    end;
    g90 := t395;
  end else begin
  end;
  t396 := g90;
  t397 := Int64($0000000000000000);
  if Not_equal_integer(t396, t397) then begin
    t398 := Int64($0000000000000009);
    Print_string_newline(t398);
  end else begin
  end;
  t399 := g53;
  t400 := g9;
  t401 := g10;
  t402 := g11;
  t403 := g50;
  t404 := g51;
  t405 := g52;
  t406 := g27;
  t407 := Int64($3FD0000000000000);
  t408 := f9(t399, t400, t401, t402, t403, t404, t405, t406, t407);
  g58 := t408;
  t410 := Int64($4034400000000000);
  if not (Equal_f64(t408, t410)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_f64(t408);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t410);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t408);
  t412 := Int64($0000000000000003);
  g59 := t412;
  t413 := Int64($000000000000000A);
  t414 := Int64($0000000000000000);
  t415 := Int64($0000000000000001);
  t416 := Int64($4000000000000000);
  t417 := Int64($0000000000000005);
  g60 := t413;
  g61 := t414;
  g62 := t415;
  g63 := t416;
  g64 := t417;
  f8(t412, t413, t414, t415, t416, t417, t424, t425, t426, t427, t428);
  g65 := t424;
  g66 := t425;
  g67 := t426;
  g68 := t427;
  g69 := t428;
  t430 := Int64($000000000000000B);
  if not (Equal_string(t424, t430)) then begin
    Diagnostic_text('kava: expect failed (line 240, column 1): got ');
    Diagnostic_string(t424);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t430);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t432 := Int64($0000000000000001);
  if not (Equal_integer(t425, t432)) then begin
    Diagnostic_text('kava: expect failed (line 241, column 1): got ');
    case t425 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(', expected == ');
    case t432 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t434 := Int64($0000000000000007);
  if not (Equal_integer(t426, t434)) then begin
    Diagnostic_text('kava: expect failed (line 242, column 1): got ');
    Diagnostic_signed(t426);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t434);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t436 := Int64($400C000000000000);
  if not (Equal_f64(t427, t436)) then begin
    Diagnostic_text('kava: expect failed (line 243, column 1): got ');
    Diagnostic_f64(t427);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t436);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t438 := Int64($0000000000000008);
  if not (Equal_integer(t428, t438)) then begin
    Diagnostic_text('kava: expect failed (line 244, column 1): got ');
    Diagnostic_unsigned(t428);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t438);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t444 := g60;
  t445 := g61;
  t446 := g62;
  t447 := g63;
  t448 := g64;
  if Equal_string(t424, t444) then begin
    t449 := Int64($0000000000000001);
    t451 := t449;
  end else begin
    t450 := Int64($0000000000000000);
    t451 := t450;
  end;
  g91 := t451;
  t453 := Int64($0000000000000000);
  if Not_equal_integer(t451, t453) then begin
    if Equal_integer(t425, t445) then begin
      t454 := Int64($0000000000000001);
      t456 := t454;
    end else begin
      t455 := Int64($0000000000000000);
      t456 := t455;
    end;
    g91 := t456;
  end else begin
  end;
  t457 := g91;
  t458 := Int64($0000000000000000);
  if Not_equal_integer(t457, t458) then begin
    if Equal_integer(t426, t446) then begin
      t459 := Int64($0000000000000001);
      t461 := t459;
    end else begin
      t460 := Int64($0000000000000000);
      t461 := t460;
    end;
    g91 := t461;
  end else begin
  end;
  t462 := g91;
  t463 := Int64($0000000000000000);
  if Not_equal_integer(t462, t463) then begin
    if Equal_f64(t427, t447) then begin
      t464 := Int64($0000000000000001);
      t466 := t464;
    end else begin
      t465 := Int64($0000000000000000);
      t466 := t465;
    end;
    g91 := t466;
  end else begin
  end;
  t467 := g91;
  t468 := Int64($0000000000000000);
  if Not_equal_integer(t467, t468) then begin
    if Equal_integer(t428, t448) then begin
      t469 := Int64($0000000000000001);
      t471 := t469;
    end else begin
      t470 := Int64($0000000000000000);
      t471 := t470;
    end;
    g91 := t471;
  end else begin
  end;
  t472 := g91;
  t473 := Int64($0000000000000000);
  if Not_equal_integer(t472, t473) then begin
    t474 := Int64($000000000000000C);
    Print_string_newline(t474);
  end else begin
  end;
  Print_string_newline(t424);
  case t425 of
    0: WriteLn('TagKind.Alpha');
    1: WriteLn('TagKind.Beta');
  end;
  Print_signed_newline(t426);
  Print_f64_newline(t427);
  Print_unsigned_newline(t428);
  t480 := Int64($0000000000000000);
  g70 := t480;
  t483 := Divide_f64(t480, t480);
  g71 := t483;
  t484 := Int64($3FF0000000000000);
  t486 := Int64($4008000000000000);
  g72 := t484;
  g73 := t483;
  g74 := t486;
  if Equal_f64(t484, t484) then begin
    t493 := Int64($0000000000000001);
    t495 := t493;
  end else begin
    t494 := Int64($0000000000000000);
    t495 := t494;
  end;
  g92 := t495;
  t497 := Int64($0000000000000000);
  if Not_equal_integer(t495, t497) then begin
    if Equal_f64(t483, t483) then begin
      t498 := Int64($0000000000000001);
      t500 := t498;
    end else begin
      t499 := Int64($0000000000000000);
      t500 := t499;
    end;
    g92 := t500;
  end else begin
  end;
  t501 := g92;
  t502 := Int64($0000000000000000);
  if Not_equal_integer(t501, t502) then begin
    if Equal_f64(t486, t486) then begin
      t503 := Int64($0000000000000001);
      t505 := t503;
    end else begin
      t504 := Int64($0000000000000000);
      t505 := t504;
    end;
    g92 := t505;
  end else begin
  end;
  t506 := g92;
  t507 := Int64($0000000000000000);
  if Not_equal_integer(t506, t507) then begin
    t508 := Int64($000000000000000D);
    Print_string_newline(t508);
  end else begin
    t509 := Int64($000000000000000E);
    Print_string_newline(t509);
  end;
  if Not_equal_f64(t484, t484) then begin
    t516 := Int64($0000000000000001);
    t518 := t516;
  end else begin
    t517 := Int64($0000000000000000);
    t518 := t517;
  end;
  g93 := t518;
  t520 := Int64($0000000000000001);
  if Not_equal_integer(t518, t520) then begin
    if Not_equal_f64(t483, t483) then begin
      t521 := Int64($0000000000000001);
      t523 := t521;
    end else begin
      t522 := Int64($0000000000000000);
      t523 := t522;
    end;
    g93 := t523;
  end else begin
  end;
  t524 := g93;
  t525 := Int64($0000000000000001);
  if Not_equal_integer(t524, t525) then begin
    if Not_equal_f64(t486, t486) then begin
      t526 := Int64($0000000000000001);
      t528 := t526;
    end else begin
      t527 := Int64($0000000000000000);
      t528 := t527;
    end;
    g93 := t528;
  end else begin
  end;
  t529 := g93;
  t530 := Int64($0000000000000000);
  if Not_equal_integer(t529, t530) then begin
    t531 := Int64($000000000000000F);
    Print_string_newline(t531);
  end else begin
    t532 := Int64($0000000000000010);
    Print_string_newline(t532);
  end;
  if Not_equal_f64(t484, t484) then begin
    t539 := Int64($0000000000000001);
    t541 := t539;
  end else begin
    t540 := Int64($0000000000000000);
    t541 := t540;
  end;
  g94 := t541;
  t543 := Int64($0000000000000001);
  if Not_equal_integer(t541, t543) then begin
    if Not_equal_f64(t483, t483) then begin
      t544 := Int64($0000000000000001);
      t546 := t544;
    end else begin
      t545 := Int64($0000000000000000);
      t546 := t545;
    end;
    g94 := t546;
  end else begin
  end;
  t547 := g94;
  t548 := Int64($0000000000000001);
  if Not_equal_integer(t547, t548) then begin
    if Not_equal_f64(t486, t486) then begin
      t549 := Int64($0000000000000001);
      t551 := t549;
    end else begin
      t550 := Int64($0000000000000000);
      t551 := t550;
    end;
    g94 := t551;
  end else begin
  end;
  t552 := g94;
  t553 := Int64($0000000000000000);
  if Not_equal_integer(t552, t553) then begin
    t554 := Int64($0000000000000011);
    Print_string_newline(t554);
  end else begin
    t555 := Int64($0000000000000012);
    Print_string_newline(t555);
  end;
  if Equal_f64(t484, t484) then begin
    t562 := Int64($0000000000000001);
    t564 := t562;
  end else begin
    t563 := Int64($0000000000000000);
    t564 := t563;
  end;
  g95 := t564;
  t566 := Int64($0000000000000000);
  if Not_equal_integer(t564, t566) then begin
    if Equal_f64(t483, t483) then begin
      t567 := Int64($0000000000000001);
      t569 := t567;
    end else begin
      t568 := Int64($0000000000000000);
      t569 := t568;
    end;
    g95 := t569;
  end else begin
  end;
  t570 := g95;
  t571 := Int64($0000000000000000);
  if Not_equal_integer(t570, t571) then begin
    if Equal_f64(t486, t486) then begin
      t572 := Int64($0000000000000001);
      t574 := t572;
    end else begin
      t573 := Int64($0000000000000000);
      t574 := t573;
    end;
    g95 := t574;
  end else begin
  end;
  t575 := g95;
  t576 := Int64($0000000000000000);
  if Not_equal_integer(t575, t576) then begin
    t577 := Int64($0000000000000013);
    Print_string_newline(t577);
  end else begin
    t578 := Int64($0000000000000014);
    Print_string_newline(t578);
  end;
end.
