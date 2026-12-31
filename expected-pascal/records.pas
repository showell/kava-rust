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
    t76 := Int64($0000000000000001);
    t75 := t76;
  end else begin
    if Not_equal_f64(t59, t68) then begin
      t74 := Int64($0000000000000001);
      t73 := t74;
    end else begin
      if Not_equal_f64(t60, t69) then begin
        t70 := Int64($0000000000000001);
        t72 := t70;
      end else begin
        t71 := Int64($0000000000000000);
        t72 := t71;
      end;
      t73 := t72;
    end;
    t75 := t73;
  end;
  t77 := Int64($0000000000000000);
  if Not_equal_integer(t75, t77) then begin
    t78 := Int64($0000000000000004);
    Print_string_newline(t78);
  end else begin
  end;
  t80 := Int64($4014000000000000);
  if not (Equal_f64(t63, t80)) then begin
    Diagnostic_text('kava: expect failed (line 146, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t80);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t81 := Int64($4024000000000000);
  t82 := Int64($4034000000000000);
  t83 := Int64($403E000000000000);
  t84 := Int64($4034000000000000);
  if not (Equal_f64(t82, t84)) then begin
    Diagnostic_text('kava: expect failed (line 147, column 1): got ');
    Diagnostic_f64(t82);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t84);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t95 := Int64($4024000000000000);
  t96 := Add_f64(t62, t95);
  g21 := t58;
  g22 := t59;
  g23 := t60;
  g24 := t61;
  g25 := t96;
  g26 := t63;
  if Not_equal_f64(t58, t58) then begin
    t109 := Int64($0000000000000001);
    t108 := t109;
  end else begin
    if Not_equal_f64(t59, t59) then begin
      t107 := Int64($0000000000000001);
      t106 := t107;
    end else begin
      if Not_equal_f64(t60, t60) then begin
        t103 := Int64($0000000000000001);
        t105 := t103;
      end else begin
        t104 := Int64($0000000000000000);
        t105 := t104;
      end;
      t106 := t105;
    end;
    t108 := t106;
  end;
  t110 := Int64($0000000000000000);
  if Not_equal_integer(t108, t110) then begin
    t111 := Int64($0000000000000001);
    t141 := t111;
  end else begin
    if Equal_f64(t58, t58) then begin
      if Equal_f64(t59, t59) then begin
        if Equal_f64(t60, t60) then begin
          t131 := Int64($0000000000000001);
          t133 := t131;
        end else begin
          t132 := Int64($0000000000000000);
          t133 := t132;
        end;
        t134 := t133;
      end else begin
        t135 := Int64($0000000000000000);
        t134 := t135;
      end;
      t136 := t134;
    end else begin
      t137 := Int64($0000000000000000);
      t136 := t137;
    end;
    t138 := Int64($0000000000000000);
    if Not_equal_integer(t136, t138) then begin
      if Equal_f64(t61, t61) then begin
        if Equal_f64(t62, t96) then begin
          if Equal_f64(t63, t63) then begin
            t124 := Int64($0000000000000001);
            t126 := t124;
          end else begin
            t125 := Int64($0000000000000000);
            t126 := t125;
          end;
          t127 := t126;
        end else begin
          t128 := Int64($0000000000000000);
          t127 := t128;
        end;
        t129 := t127;
      end else begin
        t130 := Int64($0000000000000000);
        t129 := t130;
      end;
      t139 := t129;
    end else begin
      t140 := Int64($0000000000000000);
      t139 := t140;
    end;
    t141 := t139;
  end;
  t142 := Int64($0000000000000000);
  if Not_equal_integer(t141, t142) then begin
    t143 := Int64($0000000000000005);
    Print_string_newline(t143);
  end else begin
  end;
  t145 := Int64($4008000000000000);
  if not (Equal_f64(t61, t145)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_f64(t61);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t145);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t147 := Int64($402C000000000000);
  if not (Equal_f64(t96, t147)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_f64(t96);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t147);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t149 := Int64($4014000000000000);
  if not (Equal_f64(t63, t149)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_f64(t63);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t149);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t96);
  t151 := Int64($000000000000000A);
  g27 := t151;
  t152 := Int64($0000000000000014);
  g28 := t152;
  t153 := Int64($000000000000001E);
  g29 := t153;
  t155 := Int64($4008000000000000);
  t156 := f0(t153, t155);
  t157 := g27;
  t158 := Int64($3FF0000000000000);
  t159 := f0(t157, t158);
  t160 := g28;
  t161 := Int64($4000000000000000);
  t162 := f0(t160, t161);
  g30 := t159;
  g31 := t162;
  g32 := t156;
  t164 := Int64($3FF0000000000000);
  if not (Equal_f64(t159, t164)) then begin
    Diagnostic_text('kava: expect failed (line 170, column 1): got ');
    Diagnostic_f64(t159);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t164);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t166 := Int64($4000000000000000);
  if not (Equal_f64(t162, t166)) then begin
    Diagnostic_text('kava: expect failed (line 171, column 1): got ');
    Diagnostic_f64(t162);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t166);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t168 := Int64($4008000000000000);
  if not (Equal_f64(t156, t168)) then begin
    Diagnostic_text('kava: expect failed (line 172, column 1): got ');
    Diagnostic_f64(t156);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t168);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t169 := Int64($0000000000000028);
  g33 := t169;
  t170 := Int64($0000000000000032);
  g34 := t170;
  t171 := Int64($000000000000003C);
  g35 := t171;
  f1(t169, t159, t162, t156, t176, t177, t178);
  t179 := g35;
  t180 := Int64($4018000000000000);
  t181 := f0(t179, t180);
  t182 := g34;
  t183 := Int64($4010000000000000);
  t184 := f0(t182, t183);
  g36 := t184;
  g37 := t177;
  g38 := t181;
  t186 := Int64($4010000000000000);
  if not (Equal_f64(t184, t186)) then begin
    Diagnostic_text('kava: expect failed (line 182, column 1): got ');
    Diagnostic_f64(t184);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t186);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t188 := Int64($4000000000000000);
  if not (Equal_f64(t177, t188)) then begin
    Diagnostic_text('kava: expect failed (line 183, column 1): got ');
    Diagnostic_f64(t177);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t188);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t190 := Int64($4018000000000000);
  if not (Equal_f64(t181, t190)) then begin
    Diagnostic_text('kava: expect failed (line 184, column 1): got ');
    Diagnostic_f64(t181);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t190);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t191 := Length(Int64($0000000000000000));
  t192 := Int64($0000000000000006);
  if not (Equal_integer(t191, t192)) then begin
    Diagnostic_text('kava: expect failed (line 185, column 1): got ');
    Diagnostic_signed(t191);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t192);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t193 := Int64($0000000000000000);
  t194 := Index(Int64($0000000000000000), t193, 'kava: index out of bounds'#10, 1);
  t195 := Int64($000000000000001E);
  if not (Equal_integer(t194, t195)) then begin
    Diagnostic_text('kava: expect failed (line 186, column 1): got ');
    Diagnostic_signed(t194);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t195);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t196 := Int64($0000000000000001);
  t197 := Index(Int64($0000000000000000), t196, 'kava: index out of bounds'#10, 1);
  t198 := Int64($000000000000000A);
  if not (Equal_integer(t197, t198)) then begin
    Diagnostic_text('kava: expect failed (line 187, column 1): got ');
    Diagnostic_signed(t197);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t198);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t199 := Int64($0000000000000002);
  t200 := Index(Int64($0000000000000000), t199, 'kava: index out of bounds'#10, 1);
  t201 := Int64($0000000000000014);
  if not (Equal_integer(t200, t201)) then begin
    Diagnostic_text('kava: expect failed (line 188, column 1): got ');
    Diagnostic_signed(t200);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t201);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t202 := Int64($0000000000000003);
  t203 := Index(Int64($0000000000000000), t202, 'kava: index out of bounds'#10, 1);
  t204 := Int64($0000000000000028);
  if not (Equal_integer(t203, t204)) then begin
    Diagnostic_text('kava: expect failed (line 189, column 1): got ');
    Diagnostic_signed(t203);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t204);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t205 := Int64($0000000000000004);
  t206 := Index(Int64($0000000000000000), t205, 'kava: index out of bounds'#10, 1);
  t207 := Int64($000000000000003C);
  if not (Equal_integer(t206, t207)) then begin
    Diagnostic_text('kava: expect failed (line 190, column 1): got ');
    Diagnostic_signed(t206);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t207);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t208 := Int64($0000000000000005);
  t209 := Index(Int64($0000000000000000), t208, 'kava: index out of bounds'#10, 1);
  t210 := Int64($0000000000000032);
  if not (Equal_integer(t209, t210)) then begin
    Diagnostic_text('kava: expect failed (line 191, column 1): got ');
    Diagnostic_signed(t209);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t210);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t211 := Length(Int64($0000000000000000));
  Print_signed_newline(t211);
  t212 := Int64($0000000000000001);
  g39 := t212;
  t213 := Int64($0000000000000000);
  g40 := t213;
  t215 := g9;
  t216 := g10;
  t217 := g11;
  t218 := g12;
  t219 := g13;
  t220 := g14;
  f6(t213, t215, t216, t217, t218, t219, t220, t221, t222, t223);
  g41 := t221;
  g42 := t222;
  g43 := t223;
  t227 := g12;
  t228 := g13;
  t229 := g14;
  if Not_equal_f64(t221, t227) then begin
    t236 := Int64($0000000000000001);
    t235 := t236;
  end else begin
    if Not_equal_f64(t222, t228) then begin
      t234 := Int64($0000000000000001);
      t233 := t234;
    end else begin
      if Not_equal_f64(t223, t229) then begin
        t230 := Int64($0000000000000001);
        t232 := t230;
      end else begin
        t231 := Int64($0000000000000000);
        t232 := t231;
      end;
      t233 := t232;
    end;
    t235 := t233;
  end;
  t237 := Int64($0000000000000000);
  if Not_equal_integer(t235, t237) then begin
    t238 := Int64($0000000000000006);
    Print_string_newline(t238);
  end else begin
  end;
  t239 := g39;
  t240 := Int64($0000000000000001);
  if Equal_integer(t239, t240) then begin
    t241 := g36;
    t242 := g37;
    t243 := g38;
    g75 := t241;
    g76 := t242;
    g77 := t243;
  end else begin
    t244 := g9;
    t245 := g10;
    t246 := g11;
    g75 := t244;
    g76 := t245;
    g77 := t246;
  end;
  t247 := g75;
  t248 := g76;
  t249 := g77;
  g44 := t247;
  g45 := t248;
  g46 := t249;
  t253 := g36;
  t254 := g37;
  t255 := g38;
  if Not_equal_f64(t247, t253) then begin
    t262 := Int64($0000000000000001);
    t261 := t262;
  end else begin
    if Not_equal_f64(t248, t254) then begin
      t260 := Int64($0000000000000001);
      t259 := t260;
    end else begin
      if Not_equal_f64(t249, t255) then begin
        t256 := Int64($0000000000000001);
        t258 := t256;
      end else begin
        t257 := Int64($0000000000000000);
        t258 := t257;
      end;
      t259 := t258;
    end;
    t261 := t259;
  end;
  t263 := Int64($0000000000000000);
  if Not_equal_integer(t261, t263) then begin
    t264 := Int64($0000000000000007);
    Print_string_newline(t264);
  end else begin
  end;
  t265 := g40;
  t266 := Int64($0000000000000001);
  if Equal_integer(t265, t266) then begin
    t267 := g9;
    t268 := g10;
    t269 := g11;
    g78 := t267;
    g79 := t268;
    g80 := t269;
  end else begin
    t270 := g12;
    t271 := g13;
    t272 := g14;
    g78 := t270;
    g79 := t271;
    g80 := t272;
  end;
  t273 := g78;
  t274 := g79;
  t275 := g80;
  t276 := Int64($3FF0000000000000);
  if not (Equal_f64(t275, t276)) then begin
    Diagnostic_text('kava: expect failed (line 205, column 1): got ');
    Diagnostic_f64(t275);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t276);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t277 := g9;
  t278 := g10;
  t279 := g11;
  g47 := t277;
  g48 := t278;
  g49 := t279;
  t280 := Int64($3FF8000000000000);
  t281 := Int64($4004000000000000);
  t282 := Int64($BFE0000000000000);
  g50 := t280;
  g51 := t281;
  g52 := t282;
  t283 := Int64($0000000000000004);
  g53 := t283;
  t284 := Int64($0000000000000000);
  g54 := t284;
  g81 := t283;
  while True do begin
    t286 := g54;
    t287 := g81;
    if not (Less_signed(t286, t287)) then Break;
    t288 := g47;
    t289 := g48;
    t290 := g49;
    t291 := g50;
    t292 := g51;
    t293 := g52;
    f5(t288, t289, t290, t291, t292, t293, t294, t295, t296);
    g47 := t294;
    g48 := t295;
    g49 := t296;
    t297 := g54;
    t298 := Int64($0000000000000001);
    t299 := Add_i64(t297, t298, 'kava: i64 overflow'#10, 1);
    g54 := t299;
  end;
  t300 := g47;
  t301 := g48;
  t302 := g49;
  t303 := Int64($4018000000000000);
  t304 := Int64($4024000000000000);
  t305 := Int64($C000000000000000);
  if Not_equal_f64(t300, t303) then begin
    t312 := Int64($0000000000000001);
    t311 := t312;
  end else begin
    if Not_equal_f64(t301, t304) then begin
      t310 := Int64($0000000000000001);
      t309 := t310;
    end else begin
      if Not_equal_f64(t302, t305) then begin
        t306 := Int64($0000000000000001);
        t308 := t306;
      end else begin
        t307 := Int64($0000000000000000);
        t308 := t307;
      end;
      t309 := t308;
    end;
    t311 := t309;
  end;
  t313 := Int64($0000000000000000);
  if Not_equal_integer(t311, t313) then begin
    t314 := Int64($0000000000000008);
    Print_string_newline(t314);
  end else begin
  end;
  t315 := g47;
  Print_f64_newline(t315);
  t316 := g48;
  Print_f64_newline(t316);
  t317 := g49;
  Print_f64_newline(t317);
  t318 := g53;
  t319 := g9;
  t320 := g10;
  t321 := g11;
  t322 := g50;
  t323 := g51;
  t324 := g52;
  f7(t318, t319, t320, t321, t322, t323, t324, t325, t326, t327);
  g55 := t325;
  g56 := t326;
  g57 := t327;
  t331 := g47;
  t332 := g48;
  t333 := g49;
  if Not_equal_f64(t325, t331) then begin
    t340 := Int64($0000000000000001);
    t339 := t340;
  end else begin
    if Not_equal_f64(t326, t332) then begin
      t338 := Int64($0000000000000001);
      t337 := t338;
    end else begin
      if Not_equal_f64(t327, t333) then begin
        t334 := Int64($0000000000000001);
        t336 := t334;
      end else begin
        t335 := Int64($0000000000000000);
        t336 := t335;
      end;
      t337 := t336;
    end;
    t339 := t337;
  end;
  t341 := Int64($0000000000000000);
  if Not_equal_integer(t339, t341) then begin
    t342 := Int64($0000000000000009);
    Print_string_newline(t342);
  end else begin
  end;
  t343 := g53;
  t344 := g9;
  t345 := g10;
  t346 := g11;
  t347 := g50;
  t348 := g51;
  t349 := g52;
  t350 := g27;
  t351 := Int64($3FD0000000000000);
  t352 := f9(t343, t344, t345, t346, t347, t348, t349, t350, t351);
  g58 := t352;
  t354 := Int64($4034400000000000);
  if not (Equal_f64(t352, t354)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_f64(t352);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t354);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  Print_f64_newline(t352);
  t356 := Int64($0000000000000003);
  g59 := t356;
  t357 := Int64($000000000000000A);
  t358 := Int64($0000000000000000);
  t359 := Int64($0000000000000001);
  t360 := Int64($4000000000000000);
  t361 := Int64($0000000000000005);
  g60 := t357;
  g61 := t358;
  g62 := t359;
  g63 := t360;
  g64 := t361;
  f8(t356, t357, t358, t359, t360, t361, t368, t369, t370, t371, t372);
  g65 := t368;
  g66 := t369;
  g67 := t370;
  g68 := t371;
  g69 := t372;
  t374 := Int64($000000000000000B);
  if not (Equal_string(t368, t374)) then begin
    Diagnostic_text('kava: expect failed (line 240, column 1): got ');
    Diagnostic_string(t368);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t374);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t376 := Int64($0000000000000001);
  if not (Equal_integer(t369, t376)) then begin
    Diagnostic_text('kava: expect failed (line 241, column 1): got ');
    case t369 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(', expected == ');
    case t376 of
      0: Diagnostic_text('TagKind.Alpha');
      1: Diagnostic_text('TagKind.Beta');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t378 := Int64($0000000000000007);
  if not (Equal_integer(t370, t378)) then begin
    Diagnostic_text('kava: expect failed (line 242, column 1): got ');
    Diagnostic_signed(t370);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t378);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t380 := Int64($400C000000000000);
  if not (Equal_f64(t371, t380)) then begin
    Diagnostic_text('kava: expect failed (line 243, column 1): got ');
    Diagnostic_f64(t371);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t380);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t382 := Int64($0000000000000008);
  if not (Equal_integer(t372, t382)) then begin
    Diagnostic_text('kava: expect failed (line 244, column 1): got ');
    Diagnostic_unsigned(t372);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t382);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t388 := g60;
  t389 := g61;
  t390 := g62;
  t391 := g63;
  t392 := g64;
  if Equal_string(t368, t388) then begin
    if Equal_integer(t369, t389) then begin
      if Equal_integer(t370, t390) then begin
        if Equal_f64(t371, t391) then begin
          if Equal_integer(t372, t392) then begin
            t393 := Int64($0000000000000001);
            t395 := t393;
          end else begin
            t394 := Int64($0000000000000000);
            t395 := t394;
          end;
          t396 := t395;
        end else begin
          t397 := Int64($0000000000000000);
          t396 := t397;
        end;
        t398 := t396;
      end else begin
        t399 := Int64($0000000000000000);
        t398 := t399;
      end;
      t400 := t398;
    end else begin
      t401 := Int64($0000000000000000);
      t400 := t401;
    end;
    t402 := t400;
  end else begin
    t403 := Int64($0000000000000000);
    t402 := t403;
  end;
  t404 := Int64($0000000000000000);
  if Not_equal_integer(t402, t404) then begin
    t405 := Int64($000000000000000C);
    Print_string_newline(t405);
  end else begin
  end;
  Print_string_newline(t368);
  case t369 of
    0: WriteLn('TagKind.Alpha');
    1: WriteLn('TagKind.Beta');
  end;
  Print_signed_newline(t370);
  Print_f64_newline(t371);
  Print_unsigned_newline(t372);
  t411 := Int64($0000000000000000);
  g70 := t411;
  t414 := Divide_f64(t411, t411);
  g71 := t414;
  t415 := Int64($3FF0000000000000);
  t417 := Int64($4008000000000000);
  g72 := t415;
  g73 := t414;
  g74 := t417;
  if Equal_f64(t415, t415) then begin
    if Equal_f64(t414, t414) then begin
      if Equal_f64(t417, t417) then begin
        t424 := Int64($0000000000000001);
        t426 := t424;
      end else begin
        t425 := Int64($0000000000000000);
        t426 := t425;
      end;
      t427 := t426;
    end else begin
      t428 := Int64($0000000000000000);
      t427 := t428;
    end;
    t429 := t427;
  end else begin
    t430 := Int64($0000000000000000);
    t429 := t430;
  end;
  t431 := Int64($0000000000000000);
  if Not_equal_integer(t429, t431) then begin
    t432 := Int64($000000000000000D);
    Print_string_newline(t432);
  end else begin
    t433 := Int64($000000000000000E);
    Print_string_newline(t433);
  end;
  if Not_equal_f64(t415, t415) then begin
    t446 := Int64($0000000000000001);
    t445 := t446;
  end else begin
    if Not_equal_f64(t414, t414) then begin
      t444 := Int64($0000000000000001);
      t443 := t444;
    end else begin
      if Not_equal_f64(t417, t417) then begin
        t440 := Int64($0000000000000001);
        t442 := t440;
      end else begin
        t441 := Int64($0000000000000000);
        t442 := t441;
      end;
      t443 := t442;
    end;
    t445 := t443;
  end;
  t447 := Int64($0000000000000000);
  if Not_equal_integer(t445, t447) then begin
    t448 := Int64($000000000000000F);
    Print_string_newline(t448);
  end else begin
    t449 := Int64($0000000000000010);
    Print_string_newline(t449);
  end;
  if Not_equal_f64(t415, t415) then begin
    t462 := Int64($0000000000000001);
    t461 := t462;
  end else begin
    if Not_equal_f64(t414, t414) then begin
      t460 := Int64($0000000000000001);
      t459 := t460;
    end else begin
      if Not_equal_f64(t417, t417) then begin
        t456 := Int64($0000000000000001);
        t458 := t456;
      end else begin
        t457 := Int64($0000000000000000);
        t458 := t457;
      end;
      t459 := t458;
    end;
    t461 := t459;
  end;
  t463 := Int64($0000000000000000);
  if Not_equal_integer(t461, t463) then begin
    t464 := Int64($0000000000000011);
    Print_string_newline(t464);
  end else begin
    t465 := Int64($0000000000000012);
    Print_string_newline(t465);
  end;
  if Equal_f64(t415, t415) then begin
    if Equal_f64(t414, t414) then begin
      if Equal_f64(t417, t417) then begin
        t472 := Int64($0000000000000001);
        t474 := t472;
      end else begin
        t473 := Int64($0000000000000000);
        t474 := t473;
      end;
      t475 := t474;
    end else begin
      t476 := Int64($0000000000000000);
      t475 := t476;
    end;
    t477 := t475;
  end else begin
    t478 := Int64($0000000000000000);
    t477 := t478;
  end;
  t479 := Int64($0000000000000000);
  if Not_equal_integer(t477, t479) then begin
    t480 := Int64($0000000000000013);
    Print_string_newline(t480);
  end else begin
    t481 := Int64($0000000000000014);
    Print_string_newline(t481);
  end;
end.
