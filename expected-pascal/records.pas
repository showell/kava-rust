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
  t579: Int64;
  t580: Int64;
  t581: Int64;
  t582: Int64;
  t583: Int64;
  t584: Int64;
  t585: Int64;
  t586: Int64;
  t587: Int64;
  t588: Int64;
  t589: Int64;
  t590: Int64;
  t591: Int64;
  t592: Int64;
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
  t70 := Int64($0000000000000000);
  g75 := t70;
  if Not_equal_f64(t58, t67) then begin
    t71 := Int64($0000000000000001);
    t73 := t71;
  end else begin
    t72 := Int64($0000000000000000);
    t73 := t72;
  end;
  g75 := t73;
  t75 := Int64($0000000000000001);
  if Not_equal_integer(t73, t75) then begin
    if Not_equal_f64(t59, t68) then begin
      t76 := Int64($0000000000000001);
      t78 := t76;
    end else begin
      t77 := Int64($0000000000000000);
      t78 := t77;
    end;
    g75 := t78;
  end else begin
  end;
  t79 := g75;
  t80 := Int64($0000000000000001);
  if Not_equal_integer(t79, t80) then begin
    if Not_equal_f64(t60, t69) then begin
      t81 := Int64($0000000000000001);
      t83 := t81;
    end else begin
      t82 := Int64($0000000000000000);
      t83 := t82;
    end;
    g75 := t83;
  end else begin
  end;
  t84 := g75;
  t85 := Int64($0000000000000000);
  if Not_equal_integer(t84, t85) then begin
    t86 := Int64($0000000000000004);
    Print_string_newline(t86);
  end else begin
  end;
  t88 := Int64($4014000000000000);
  if not (Equal_f64(t63, t88)) then begin
    Diagnostic_text('kava: expect failed (line 146, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t88);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t89 := Int64($4024000000000000);
  t90 := Int64($4034000000000000);
  t91 := Int64($403E000000000000);
  t92 := Int64($4034000000000000);
  if not (Equal_f64(t90, t92)) then begin
    Diagnostic_text('kava: expect failed (line 147, column 1): got ');
    Diagnostic_f64(t90);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t92);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t103 := Int64($4024000000000000);
  t104 := Add_f64(t62, t103);
  g21 := t58;
  g22 := t59;
  g23 := t60;
  g24 := t61;
  g25 := t104;
  g26 := t63;
  t111 := Int64($0000000000000000);
  g76 := t111;
  if Not_equal_f64(t58, t58) then begin
    t112 := Int64($0000000000000001);
    t114 := t112;
  end else begin
    t113 := Int64($0000000000000000);
    t114 := t113;
  end;
  g76 := t114;
  t116 := Int64($0000000000000001);
  if Not_equal_integer(t114, t116) then begin
    if Not_equal_f64(t59, t59) then begin
      t117 := Int64($0000000000000001);
      t119 := t117;
    end else begin
      t118 := Int64($0000000000000000);
      t119 := t118;
    end;
    g76 := t119;
  end else begin
  end;
  t120 := g76;
  t121 := Int64($0000000000000001);
  if Not_equal_integer(t120, t121) then begin
    if Not_equal_f64(t60, t60) then begin
      t122 := Int64($0000000000000001);
      t124 := t122;
    end else begin
      t123 := Int64($0000000000000000);
      t124 := t123;
    end;
    g76 := t124;
  end else begin
  end;
  t125 := g76;
  t126 := Int64($0000000000000000);
  if Not_equal_integer(t125, t126) then begin
    t127 := Int64($0000000000000001);
    t174 := t127;
  end else begin
    t140 := Int64($0000000000000001);
    g77 := t140;
    t141 := Int64($0000000000000001);
    g78 := t141;
    if Equal_f64(t58, t58) then begin
      t142 := Int64($0000000000000001);
      t144 := t142;
    end else begin
      t143 := Int64($0000000000000000);
      t144 := t143;
    end;
    g78 := t144;
    t146 := Int64($0000000000000000);
    if Not_equal_integer(t144, t146) then begin
      if Equal_f64(t59, t59) then begin
        t147 := Int64($0000000000000001);
        t149 := t147;
      end else begin
        t148 := Int64($0000000000000000);
        t149 := t148;
      end;
      g78 := t149;
    end else begin
    end;
    t150 := g78;
    t151 := Int64($0000000000000000);
    if Not_equal_integer(t150, t151) then begin
      if Equal_f64(t60, t60) then begin
        t152 := Int64($0000000000000001);
        t154 := t152;
      end else begin
        t153 := Int64($0000000000000000);
        t154 := t153;
      end;
      g78 := t154;
    end else begin
    end;
    t155 := g78;
    g77 := t155;
    t157 := Int64($0000000000000000);
    if Not_equal_integer(t155, t157) then begin
      t158 := Int64($0000000000000001);
      g79 := t158;
      if Equal_f64(t61, t61) then begin
        t159 := Int64($0000000000000001);
        t161 := t159;
      end else begin
        t160 := Int64($0000000000000000);
        t161 := t160;
      end;
      g79 := t161;
      t163 := Int64($0000000000000000);
      if Not_equal_integer(t161, t163) then begin
        if Equal_f64(t62, t104) then begin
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
      t168 := Int64($0000000000000000);
      if Not_equal_integer(t167, t168) then begin
        if Equal_f64(t63, t63) then begin
          t169 := Int64($0000000000000001);
          t171 := t169;
        end else begin
          t170 := Int64($0000000000000000);
          t171 := t170;
        end;
        g79 := t171;
      end else begin
      end;
      t172 := g79;
      g77 := t172;
    end else begin
    end;
    t173 := g77;
    t174 := t173;
  end;
  t175 := Int64($0000000000000000);
  if Not_equal_integer(t174, t175) then begin
    t176 := Int64($0000000000000005);
    Print_string_newline(t176);
  end else begin
  end;
  t178 := Int64($4008000000000000);
  if not (Equal_f64(t61, t178)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_f64(t61);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t178);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t180 := Int64($402C000000000000);
  if not (Equal_f64(t104, t180)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_f64(t104);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t180);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t182 := Int64($4014000000000000);
  if not (Equal_f64(t63, t182)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t182);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t104);
  t184 := Int64($000000000000000A);
  g27 := t184;
  t185 := Int64($0000000000000014);
  g28 := t185;
  t186 := Int64($000000000000001E);
  g29 := t186;
  t188 := Int64($4008000000000000);
  t189 := f0(t186, t188);
  t190 := g27;
  t191 := Int64($3FF0000000000000);
  t192 := f0(t190, t191);
  t193 := g28;
  t194 := Int64($4000000000000000);
  t195 := f0(t193, t194);
  g30 := t192;
  g31 := t195;
  g32 := t189;
  t197 := Int64($3FF0000000000000);
  if not (Equal_f64(t192, t197)) then begin
    Diagnostic_text('kava: expect failed (line 170, column 1): got ');
    Diagnostic_f64(t192);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t197);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t199 := Int64($4000000000000000);
  if not (Equal_f64(t195, t199)) then begin
    Diagnostic_text('kava: expect failed (line 171, column 1): got ');
    Diagnostic_f64(t195);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t199);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t201 := Int64($4008000000000000);
  if not (Equal_f64(t189, t201)) then begin
    Diagnostic_text('kava: expect failed (line 172, column 1): got ');
    Diagnostic_f64(t189);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t201);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t202 := Int64($0000000000000028);
  g33 := t202;
  t203 := Int64($0000000000000032);
  g34 := t203;
  t204 := Int64($000000000000003C);
  g35 := t204;
  f1(t202, t192, t195, t189, t209, t210, t211);
  t212 := g35;
  t213 := Int64($4018000000000000);
  t214 := f0(t212, t213);
  t215 := g34;
  t216 := Int64($4010000000000000);
  t217 := f0(t215, t216);
  g36 := t217;
  g37 := t210;
  g38 := t214;
  t219 := Int64($4010000000000000);
  if not (Equal_f64(t217, t219)) then begin
    Diagnostic_text('kava: expect failed (line 182, column 1): got ');
    Diagnostic_f64(t217);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t219);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t221 := Int64($4000000000000000);
  if not (Equal_f64(t210, t221)) then begin
    Diagnostic_text('kava: expect failed (line 183, column 1): got ');
    Diagnostic_f64(t210);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t221);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t223 := Int64($4018000000000000);
  if not (Equal_f64(t214, t223)) then begin
    Diagnostic_text('kava: expect failed (line 184, column 1): got ');
    Diagnostic_f64(t214);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t223);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t224 := Length(Int64($0000000000000000));
  t225 := Int64($0000000000000006);
  if not (Equal_integer(t224, t225)) then begin
    Diagnostic_text('kava: expect failed (line 185, column 1): got ');
    Diagnostic_signed(t224);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t225);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t226 := Int64($0000000000000000);
  t227 := Index(Int64($0000000000000000), t226, 'kava: index out of bounds'#10, 1);
  t228 := Int64($000000000000001E);
  if not (Equal_integer(t227, t228)) then begin
    Diagnostic_text('kava: expect failed (line 186, column 1): got ');
    Diagnostic_signed(t227);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t228);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t229 := Int64($0000000000000001);
  t230 := Index(Int64($0000000000000000), t229, 'kava: index out of bounds'#10, 1);
  t231 := Int64($000000000000000A);
  if not (Equal_integer(t230, t231)) then begin
    Diagnostic_text('kava: expect failed (line 187, column 1): got ');
    Diagnostic_signed(t230);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t231);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t232 := Int64($0000000000000002);
  t233 := Index(Int64($0000000000000000), t232, 'kava: index out of bounds'#10, 1);
  t234 := Int64($0000000000000014);
  if not (Equal_integer(t233, t234)) then begin
    Diagnostic_text('kava: expect failed (line 188, column 1): got ');
    Diagnostic_signed(t233);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t234);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t235 := Int64($0000000000000003);
  t236 := Index(Int64($0000000000000000), t235, 'kava: index out of bounds'#10, 1);
  t237 := Int64($0000000000000028);
  if not (Equal_integer(t236, t237)) then begin
    Diagnostic_text('kava: expect failed (line 189, column 1): got ');
    Diagnostic_signed(t236);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t237);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t238 := Int64($0000000000000004);
  t239 := Index(Int64($0000000000000000), t238, 'kava: index out of bounds'#10, 1);
  t240 := Int64($000000000000003C);
  if not (Equal_integer(t239, t240)) then begin
    Diagnostic_text('kava: expect failed (line 190, column 1): got ');
    Diagnostic_signed(t239);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t240);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t241 := Int64($0000000000000005);
  t242 := Index(Int64($0000000000000000), t241, 'kava: index out of bounds'#10, 1);
  t243 := Int64($0000000000000032);
  if not (Equal_integer(t242, t243)) then begin
    Diagnostic_text('kava: expect failed (line 191, column 1): got ');
    Diagnostic_signed(t242);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t243);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t244 := Length(Int64($0000000000000000));
  Print_signed_newline(t244);
  t245 := Int64($0000000000000001);
  g39 := t245;
  t246 := Int64($0000000000000000);
  g40 := t246;
  t248 := g9;
  t249 := g10;
  t250 := g11;
  t251 := g12;
  t252 := g13;
  t253 := g14;
  f6(t246, t248, t249, t250, t251, t252, t253, t254, t255, t256);
  g41 := t254;
  g42 := t255;
  g43 := t256;
  t260 := g12;
  t261 := g13;
  t262 := g14;
  t263 := Int64($0000000000000000);
  g80 := t263;
  if Not_equal_f64(t254, t260) then begin
    t264 := Int64($0000000000000001);
    t266 := t264;
  end else begin
    t265 := Int64($0000000000000000);
    t266 := t265;
  end;
  g80 := t266;
  t268 := Int64($0000000000000001);
  if Not_equal_integer(t266, t268) then begin
    if Not_equal_f64(t255, t261) then begin
      t269 := Int64($0000000000000001);
      t271 := t269;
    end else begin
      t270 := Int64($0000000000000000);
      t271 := t270;
    end;
    g80 := t271;
  end else begin
  end;
  t272 := g80;
  t273 := Int64($0000000000000001);
  if Not_equal_integer(t272, t273) then begin
    if Not_equal_f64(t256, t262) then begin
      t274 := Int64($0000000000000001);
      t276 := t274;
    end else begin
      t275 := Int64($0000000000000000);
      t276 := t275;
    end;
    g80 := t276;
  end else begin
  end;
  t277 := g80;
  t278 := Int64($0000000000000000);
  if Not_equal_integer(t277, t278) then begin
    t279 := Int64($0000000000000006);
    Print_string_newline(t279);
  end else begin
  end;
  t280 := g39;
  t281 := Int64($0000000000000001);
  if Equal_integer(t280, t281) then begin
    t282 := g36;
    t283 := g37;
    t284 := g38;
    g81 := t282;
    g82 := t283;
    g83 := t284;
  end else begin
    t285 := g9;
    t286 := g10;
    t287 := g11;
    g81 := t285;
    g82 := t286;
    g83 := t287;
  end;
  t288 := g81;
  t289 := g82;
  t290 := g83;
  g44 := t288;
  g45 := t289;
  g46 := t290;
  t294 := g36;
  t295 := g37;
  t296 := g38;
  t297 := Int64($0000000000000000);
  g84 := t297;
  if Not_equal_f64(t288, t294) then begin
    t298 := Int64($0000000000000001);
    t300 := t298;
  end else begin
    t299 := Int64($0000000000000000);
    t300 := t299;
  end;
  g84 := t300;
  t302 := Int64($0000000000000001);
  if Not_equal_integer(t300, t302) then begin
    if Not_equal_f64(t289, t295) then begin
      t303 := Int64($0000000000000001);
      t305 := t303;
    end else begin
      t304 := Int64($0000000000000000);
      t305 := t304;
    end;
    g84 := t305;
  end else begin
  end;
  t306 := g84;
  t307 := Int64($0000000000000001);
  if Not_equal_integer(t306, t307) then begin
    if Not_equal_f64(t290, t296) then begin
      t308 := Int64($0000000000000001);
      t310 := t308;
    end else begin
      t309 := Int64($0000000000000000);
      t310 := t309;
    end;
    g84 := t310;
  end else begin
  end;
  t311 := g84;
  t312 := Int64($0000000000000000);
  if Not_equal_integer(t311, t312) then begin
    t313 := Int64($0000000000000007);
    Print_string_newline(t313);
  end else begin
  end;
  t314 := g40;
  t315 := Int64($0000000000000001);
  if Equal_integer(t314, t315) then begin
    t316 := g9;
    t317 := g10;
    t318 := g11;
    g85 := t316;
    g86 := t317;
    g87 := t318;
  end else begin
    t319 := g12;
    t320 := g13;
    t321 := g14;
    g85 := t319;
    g86 := t320;
    g87 := t321;
  end;
  t322 := g85;
  t323 := g86;
  t324 := g87;
  t325 := Int64($3FF0000000000000);
  if not (Equal_f64(t324, t325)) then begin
    Diagnostic_text('kava: expect failed (line 205, column 1): got ');
    Diagnostic_f64(t324);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t325);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t326 := g9;
  t327 := g10;
  t328 := g11;
  g47 := t326;
  g48 := t327;
  g49 := t328;
  t329 := Int64($3FF8000000000000);
  t330 := Int64($4004000000000000);
  t331 := Int64($BFE0000000000000);
  g50 := t329;
  g51 := t330;
  g52 := t331;
  t332 := Int64($0000000000000004);
  g53 := t332;
  t333 := Int64($0000000000000000);
  g54 := t333;
  g88 := t332;
  while True do begin
    t335 := g54;
    t336 := g88;
    if not (Less_signed(t335, t336)) then Break;
    t337 := g47;
    t338 := g48;
    t339 := g49;
    t340 := g50;
    t341 := g51;
    t342 := g52;
    f5(t337, t338, t339, t340, t341, t342, t343, t344, t345);
    g47 := t343;
    g48 := t344;
    g49 := t345;
    t346 := g54;
    t347 := Int64($0000000000000001);
    t348 := Add_i64(t346, t347, 'kava: i64 overflow'#10, 1);
    g54 := t348;
  end;
  t349 := g47;
  t350 := g48;
  t351 := g49;
  t352 := Int64($4018000000000000);
  t353 := Int64($4024000000000000);
  t354 := Int64($C000000000000000);
  t355 := Int64($0000000000000000);
  g89 := t355;
  if Not_equal_f64(t349, t352) then begin
    t356 := Int64($0000000000000001);
    t358 := t356;
  end else begin
    t357 := Int64($0000000000000000);
    t358 := t357;
  end;
  g89 := t358;
  t360 := Int64($0000000000000001);
  if Not_equal_integer(t358, t360) then begin
    if Not_equal_f64(t350, t353) then begin
      t361 := Int64($0000000000000001);
      t363 := t361;
    end else begin
      t362 := Int64($0000000000000000);
      t363 := t362;
    end;
    g89 := t363;
  end else begin
  end;
  t364 := g89;
  t365 := Int64($0000000000000001);
  if Not_equal_integer(t364, t365) then begin
    if Not_equal_f64(t351, t354) then begin
      t366 := Int64($0000000000000001);
      t368 := t366;
    end else begin
      t367 := Int64($0000000000000000);
      t368 := t367;
    end;
    g89 := t368;
  end else begin
  end;
  t369 := g89;
  t370 := Int64($0000000000000000);
  if Not_equal_integer(t369, t370) then begin
    t371 := Int64($0000000000000008);
    Print_string_newline(t371);
  end else begin
  end;
  t372 := g47;
  Print_f64_newline(t372);
  t373 := g48;
  Print_f64_newline(t373);
  t374 := g49;
  Print_f64_newline(t374);
  t375 := g53;
  t376 := g9;
  t377 := g10;
  t378 := g11;
  t379 := g50;
  t380 := g51;
  t381 := g52;
  f7(t375, t376, t377, t378, t379, t380, t381, t382, t383, t384);
  g55 := t382;
  g56 := t383;
  g57 := t384;
  t388 := g47;
  t389 := g48;
  t390 := g49;
  t391 := Int64($0000000000000000);
  g90 := t391;
  if Not_equal_f64(t382, t388) then begin
    t392 := Int64($0000000000000001);
    t394 := t392;
  end else begin
    t393 := Int64($0000000000000000);
    t394 := t393;
  end;
  g90 := t394;
  t396 := Int64($0000000000000001);
  if Not_equal_integer(t394, t396) then begin
    if Not_equal_f64(t383, t389) then begin
      t397 := Int64($0000000000000001);
      t399 := t397;
    end else begin
      t398 := Int64($0000000000000000);
      t399 := t398;
    end;
    g90 := t399;
  end else begin
  end;
  t400 := g90;
  t401 := Int64($0000000000000001);
  if Not_equal_integer(t400, t401) then begin
    if Not_equal_f64(t384, t390) then begin
      t402 := Int64($0000000000000001);
      t404 := t402;
    end else begin
      t403 := Int64($0000000000000000);
      t404 := t403;
    end;
    g90 := t404;
  end else begin
  end;
  t405 := g90;
  t406 := Int64($0000000000000000);
  if Not_equal_integer(t405, t406) then begin
    t407 := Int64($0000000000000009);
    Print_string_newline(t407);
  end else begin
  end;
  t408 := g53;
  t409 := g9;
  t410 := g10;
  t411 := g11;
  t412 := g50;
  t413 := g51;
  t414 := g52;
  t415 := g27;
  t416 := Int64($3FD0000000000000);
  t417 := f9(t408, t409, t410, t411, t412, t413, t414, t415, t416);
  g58 := t417;
  t419 := Int64($4034400000000000);
  if not (Equal_f64(t417, t419)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_f64(t417);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t419);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t417);
  t421 := Int64($0000000000000003);
  g59 := t421;
  t422 := Int64($000000000000000A);
  t423 := Int64($0000000000000000);
  t424 := Int64($0000000000000001);
  t425 := Int64($4000000000000000);
  t426 := Int64($0000000000000005);
  g60 := t422;
  g61 := t423;
  g62 := t424;
  g63 := t425;
  g64 := t426;
  f8(t421, t422, t423, t424, t425, t426, t433, t434, t435, t436, t437);
  g65 := t433;
  g66 := t434;
  g67 := t435;
  g68 := t436;
  g69 := t437;
  t439 := Int64($000000000000000B);
  if not (Equal_string(t433, t439)) then begin
    Diagnostic_text('kava: expect failed (line 240, column 1): got ');
    Diagnostic_string(t433);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t439);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t441 := Int64($0000000000000001);
  if not (Equal_integer(t434, t441)) then begin
    Diagnostic_text('kava: expect failed (line 241, column 1): got ');
    case t434 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(', expected == ');
    case t441 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t443 := Int64($0000000000000007);
  if not (Equal_integer(t435, t443)) then begin
    Diagnostic_text('kava: expect failed (line 242, column 1): got ');
    Diagnostic_signed(t435);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t443);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t445 := Int64($400C000000000000);
  if not (Equal_f64(t436, t445)) then begin
    Diagnostic_text('kava: expect failed (line 243, column 1): got ');
    Diagnostic_f64(t436);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t445);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t447 := Int64($0000000000000008);
  if not (Equal_integer(t437, t447)) then begin
    Diagnostic_text('kava: expect failed (line 244, column 1): got ');
    Diagnostic_unsigned(t437);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t447);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t453 := g60;
  t454 := g61;
  t455 := g62;
  t456 := g63;
  t457 := g64;
  t458 := Int64($0000000000000001);
  g91 := t458;
  if Equal_string(t433, t453) then begin
    t459 := Int64($0000000000000001);
    t461 := t459;
  end else begin
    t460 := Int64($0000000000000000);
    t461 := t460;
  end;
  g91 := t461;
  t463 := Int64($0000000000000000);
  if Not_equal_integer(t461, t463) then begin
    if Equal_integer(t434, t454) then begin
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
    if Equal_integer(t435, t455) then begin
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
    if Equal_f64(t436, t456) then begin
      t474 := Int64($0000000000000001);
      t476 := t474;
    end else begin
      t475 := Int64($0000000000000000);
      t476 := t475;
    end;
    g91 := t476;
  end else begin
  end;
  t477 := g91;
  t478 := Int64($0000000000000000);
  if Not_equal_integer(t477, t478) then begin
    if Equal_integer(t437, t457) then begin
      t479 := Int64($0000000000000001);
      t481 := t479;
    end else begin
      t480 := Int64($0000000000000000);
      t481 := t480;
    end;
    g91 := t481;
  end else begin
  end;
  t482 := g91;
  t483 := Int64($0000000000000000);
  if Not_equal_integer(t482, t483) then begin
    t484 := Int64($000000000000000C);
    Print_string_newline(t484);
  end else begin
  end;
  Print_string_newline(t433);
  case t434 of
    0: WriteLn('TagKind.Alpha');
    1: WriteLn('TagKind.Beta');
  end;
  Print_signed_newline(t435);
  Print_f64_newline(t436);
  Print_unsigned_newline(t437);
  t490 := Int64($0000000000000000);
  g70 := t490;
  t493 := Divide_f64(t490, t490);
  g71 := t493;
  t494 := Int64($3FF0000000000000);
  t496 := Int64($4008000000000000);
  g72 := t494;
  g73 := t493;
  g74 := t496;
  t503 := Int64($0000000000000001);
  g92 := t503;
  if Equal_f64(t494, t494) then begin
    t504 := Int64($0000000000000001);
    t506 := t504;
  end else begin
    t505 := Int64($0000000000000000);
    t506 := t505;
  end;
  g92 := t506;
  t508 := Int64($0000000000000000);
  if Not_equal_integer(t506, t508) then begin
    if Equal_f64(t493, t493) then begin
      t509 := Int64($0000000000000001);
      t511 := t509;
    end else begin
      t510 := Int64($0000000000000000);
      t511 := t510;
    end;
    g92 := t511;
  end else begin
  end;
  t512 := g92;
  t513 := Int64($0000000000000000);
  if Not_equal_integer(t512, t513) then begin
    if Equal_f64(t496, t496) then begin
      t514 := Int64($0000000000000001);
      t516 := t514;
    end else begin
      t515 := Int64($0000000000000000);
      t516 := t515;
    end;
    g92 := t516;
  end else begin
  end;
  t517 := g92;
  t518 := Int64($0000000000000000);
  if Not_equal_integer(t517, t518) then begin
    t519 := Int64($000000000000000D);
    Print_string_newline(t519);
  end else begin
    t520 := Int64($000000000000000E);
    Print_string_newline(t520);
  end;
  t527 := Int64($0000000000000000);
  g93 := t527;
  if Not_equal_f64(t494, t494) then begin
    t528 := Int64($0000000000000001);
    t530 := t528;
  end else begin
    t529 := Int64($0000000000000000);
    t530 := t529;
  end;
  g93 := t530;
  t532 := Int64($0000000000000001);
  if Not_equal_integer(t530, t532) then begin
    if Not_equal_f64(t493, t493) then begin
      t533 := Int64($0000000000000001);
      t535 := t533;
    end else begin
      t534 := Int64($0000000000000000);
      t535 := t534;
    end;
    g93 := t535;
  end else begin
  end;
  t536 := g93;
  t537 := Int64($0000000000000001);
  if Not_equal_integer(t536, t537) then begin
    if Not_equal_f64(t496, t496) then begin
      t538 := Int64($0000000000000001);
      t540 := t538;
    end else begin
      t539 := Int64($0000000000000000);
      t540 := t539;
    end;
    g93 := t540;
  end else begin
  end;
  t541 := g93;
  t542 := Int64($0000000000000000);
  if Not_equal_integer(t541, t542) then begin
    t543 := Int64($000000000000000F);
    Print_string_newline(t543);
  end else begin
    t544 := Int64($0000000000000010);
    Print_string_newline(t544);
  end;
  t551 := Int64($0000000000000000);
  g94 := t551;
  if Not_equal_f64(t494, t494) then begin
    t552 := Int64($0000000000000001);
    t554 := t552;
  end else begin
    t553 := Int64($0000000000000000);
    t554 := t553;
  end;
  g94 := t554;
  t556 := Int64($0000000000000001);
  if Not_equal_integer(t554, t556) then begin
    if Not_equal_f64(t493, t493) then begin
      t557 := Int64($0000000000000001);
      t559 := t557;
    end else begin
      t558 := Int64($0000000000000000);
      t559 := t558;
    end;
    g94 := t559;
  end else begin
  end;
  t560 := g94;
  t561 := Int64($0000000000000001);
  if Not_equal_integer(t560, t561) then begin
    if Not_equal_f64(t496, t496) then begin
      t562 := Int64($0000000000000001);
      t564 := t562;
    end else begin
      t563 := Int64($0000000000000000);
      t564 := t563;
    end;
    g94 := t564;
  end else begin
  end;
  t565 := g94;
  t566 := Int64($0000000000000000);
  if Not_equal_integer(t565, t566) then begin
    t567 := Int64($0000000000000011);
    Print_string_newline(t567);
  end else begin
    t568 := Int64($0000000000000012);
    Print_string_newline(t568);
  end;
  t575 := Int64($0000000000000001);
  g95 := t575;
  if Equal_f64(t494, t494) then begin
    t576 := Int64($0000000000000001);
    t578 := t576;
  end else begin
    t577 := Int64($0000000000000000);
    t578 := t577;
  end;
  g95 := t578;
  t580 := Int64($0000000000000000);
  if Not_equal_integer(t578, t580) then begin
    if Equal_f64(t493, t493) then begin
      t581 := Int64($0000000000000001);
      t583 := t581;
    end else begin
      t582 := Int64($0000000000000000);
      t583 := t582;
    end;
    g95 := t583;
  end else begin
  end;
  t584 := g95;
  t585 := Int64($0000000000000000);
  if Not_equal_integer(t584, t585) then begin
    if Equal_f64(t496, t496) then begin
      t586 := Int64($0000000000000001);
      t588 := t586;
    end else begin
      t587 := Int64($0000000000000000);
      t588 := t587;
    end;
    g95 := t588;
  end else begin
  end;
  t589 := g95;
  t590 := Int64($0000000000000000);
  if Not_equal_integer(t589, t590) then begin
    t591 := Int64($0000000000000013);
    Print_string_newline(t591);
  end else begin
    t592 := Int64($0000000000000014);
    Print_string_newline(t592);
  end;
end.
