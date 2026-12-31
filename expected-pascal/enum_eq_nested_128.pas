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
function f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64): Int64; forward;
function f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64): Int64;
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := Int64($0000000000000000);
  l4 := t4;
  if Equal_integer(t0, t2) then begin
    t5 := Int64($0000000000000001);
    l4 := t5;
    t6 := Int64($0000000000000000);
    if Equal_integer(t0, t6) then begin
      if Equal_integer(t1, t3) then begin
        t7 := Int64($0000000000000001);
        t9 := t7;
      end else begin
        t8 := Int64($0000000000000000);
        t9 := t8;
      end;
      l4 := t9;
    end else begin
    end;
    t10 := Int64($0000000000000001);
    if Equal_integer(t0, t10) then begin
      if Equal_integer(t1, t3) then begin
        t11 := Int64($0000000000000001);
        t13 := t11;
      end else begin
        t12 := Int64($0000000000000000);
        t13 := t12;
      end;
      l4 := t13;
    end else begin
    end;
    t14 := Int64($0000000000000002);
    if Equal_integer(t0, t14) then begin
      if Equal_integer(t1, t3) then begin
        t15 := Int64($0000000000000001);
        t17 := t15;
      end else begin
        t16 := Int64($0000000000000000);
        t17 := t16;
      end;
      l4 := t17;
    end else begin
    end;
    t18 := Int64($0000000000000003);
    if Equal_integer(t0, t18) then begin
      if Equal_integer(t1, t3) then begin
        t19 := Int64($0000000000000001);
        t21 := t19;
      end else begin
        t20 := Int64($0000000000000000);
        t21 := t20;
      end;
      l4 := t21;
    end else begin
    end;
    t22 := Int64($0000000000000004);
    if Equal_integer(t0, t22) then begin
      if Equal_integer(t1, t3) then begin
        t23 := Int64($0000000000000001);
        t25 := t23;
      end else begin
        t24 := Int64($0000000000000000);
        t25 := t24;
      end;
      l4 := t25;
    end else begin
    end;
    t26 := Int64($0000000000000005);
    if Equal_integer(t0, t26) then begin
      if Equal_integer(t1, t3) then begin
        t27 := Int64($0000000000000001);
        t29 := t27;
      end else begin
        t28 := Int64($0000000000000000);
        t29 := t28;
      end;
      l4 := t29;
    end else begin
    end;
    t30 := Int64($0000000000000006);
    if Equal_integer(t0, t30) then begin
      if Equal_integer(t1, t3) then begin
        t31 := Int64($0000000000000001);
        t33 := t31;
      end else begin
        t32 := Int64($0000000000000000);
        t33 := t32;
      end;
      l4 := t33;
    end else begin
    end;
    t34 := Int64($0000000000000007);
    if Equal_integer(t0, t34) then begin
      if Equal_integer(t1, t3) then begin
        t35 := Int64($0000000000000001);
        t37 := t35;
      end else begin
        t36 := Int64($0000000000000000);
        t37 := t36;
      end;
      l4 := t37;
    end else begin
    end;
    t38 := Int64($0000000000000008);
    if Equal_integer(t0, t38) then begin
      if Equal_integer(t1, t3) then begin
        t39 := Int64($0000000000000001);
        t41 := t39;
      end else begin
        t40 := Int64($0000000000000000);
        t41 := t40;
      end;
      l4 := t41;
    end else begin
    end;
    t42 := Int64($0000000000000009);
    if Equal_integer(t0, t42) then begin
      if Equal_integer(t1, t3) then begin
        t43 := Int64($0000000000000001);
        t45 := t43;
      end else begin
        t44 := Int64($0000000000000000);
        t45 := t44;
      end;
      l4 := t45;
    end else begin
    end;
    t46 := Int64($000000000000000A);
    if Equal_integer(t0, t46) then begin
      if Equal_integer(t1, t3) then begin
        t47 := Int64($0000000000000001);
        t49 := t47;
      end else begin
        t48 := Int64($0000000000000000);
        t49 := t48;
      end;
      l4 := t49;
    end else begin
    end;
    t50 := Int64($000000000000000B);
    if Equal_integer(t0, t50) then begin
      if Equal_integer(t1, t3) then begin
        t51 := Int64($0000000000000001);
        t53 := t51;
      end else begin
        t52 := Int64($0000000000000000);
        t53 := t52;
      end;
      l4 := t53;
    end else begin
    end;
    t54 := Int64($000000000000000C);
    if Equal_integer(t0, t54) then begin
      if Equal_integer(t1, t3) then begin
        t55 := Int64($0000000000000001);
        t57 := t55;
      end else begin
        t56 := Int64($0000000000000000);
        t57 := t56;
      end;
      l4 := t57;
    end else begin
    end;
    t58 := Int64($000000000000000D);
    if Equal_integer(t0, t58) then begin
      if Equal_integer(t1, t3) then begin
        t59 := Int64($0000000000000001);
        t61 := t59;
      end else begin
        t60 := Int64($0000000000000000);
        t61 := t60;
      end;
      l4 := t61;
    end else begin
    end;
    t62 := Int64($000000000000000E);
    if Equal_integer(t0, t62) then begin
      if Equal_integer(t1, t3) then begin
        t63 := Int64($0000000000000001);
        t65 := t63;
      end else begin
        t64 := Int64($0000000000000000);
        t65 := t64;
      end;
      l4 := t65;
    end else begin
    end;
    t66 := Int64($000000000000000F);
    if Equal_integer(t0, t66) then begin
      if Equal_integer(t1, t3) then begin
        t67 := Int64($0000000000000001);
        t69 := t67;
      end else begin
        t68 := Int64($0000000000000000);
        t69 := t68;
      end;
      l4 := t69;
    end else begin
    end;
    t70 := Int64($0000000000000010);
    if Equal_integer(t0, t70) then begin
      if Equal_integer(t1, t3) then begin
        t71 := Int64($0000000000000001);
        t73 := t71;
      end else begin
        t72 := Int64($0000000000000000);
        t73 := t72;
      end;
      l4 := t73;
    end else begin
    end;
    t74 := Int64($0000000000000011);
    if Equal_integer(t0, t74) then begin
      if Equal_integer(t1, t3) then begin
        t75 := Int64($0000000000000001);
        t77 := t75;
      end else begin
        t76 := Int64($0000000000000000);
        t77 := t76;
      end;
      l4 := t77;
    end else begin
    end;
    t78 := Int64($0000000000000012);
    if Equal_integer(t0, t78) then begin
      if Equal_integer(t1, t3) then begin
        t79 := Int64($0000000000000001);
        t81 := t79;
      end else begin
        t80 := Int64($0000000000000000);
        t81 := t80;
      end;
      l4 := t81;
    end else begin
    end;
    t82 := Int64($0000000000000013);
    if Equal_integer(t0, t82) then begin
      if Equal_integer(t1, t3) then begin
        t83 := Int64($0000000000000001);
        t85 := t83;
      end else begin
        t84 := Int64($0000000000000000);
        t85 := t84;
      end;
      l4 := t85;
    end else begin
    end;
    t86 := Int64($0000000000000014);
    if Equal_integer(t0, t86) then begin
      if Equal_integer(t1, t3) then begin
        t87 := Int64($0000000000000001);
        t89 := t87;
      end else begin
        t88 := Int64($0000000000000000);
        t89 := t88;
      end;
      l4 := t89;
    end else begin
    end;
    t90 := Int64($0000000000000015);
    if Equal_integer(t0, t90) then begin
      if Equal_integer(t1, t3) then begin
        t91 := Int64($0000000000000001);
        t93 := t91;
      end else begin
        t92 := Int64($0000000000000000);
        t93 := t92;
      end;
      l4 := t93;
    end else begin
    end;
    t94 := Int64($0000000000000016);
    if Equal_integer(t0, t94) then begin
      if Equal_integer(t1, t3) then begin
        t95 := Int64($0000000000000001);
        t97 := t95;
      end else begin
        t96 := Int64($0000000000000000);
        t97 := t96;
      end;
      l4 := t97;
    end else begin
    end;
    t98 := Int64($0000000000000017);
    if Equal_integer(t0, t98) then begin
      if Equal_integer(t1, t3) then begin
        t99 := Int64($0000000000000001);
        t101 := t99;
      end else begin
        t100 := Int64($0000000000000000);
        t101 := t100;
      end;
      l4 := t101;
    end else begin
    end;
    t102 := Int64($0000000000000018);
    if Equal_integer(t0, t102) then begin
      if Equal_integer(t1, t3) then begin
        t103 := Int64($0000000000000001);
        t105 := t103;
      end else begin
        t104 := Int64($0000000000000000);
        t105 := t104;
      end;
      l4 := t105;
    end else begin
    end;
    t106 := Int64($0000000000000019);
    if Equal_integer(t0, t106) then begin
      if Equal_integer(t1, t3) then begin
        t107 := Int64($0000000000000001);
        t109 := t107;
      end else begin
        t108 := Int64($0000000000000000);
        t109 := t108;
      end;
      l4 := t109;
    end else begin
    end;
    t110 := Int64($000000000000001A);
    if Equal_integer(t0, t110) then begin
      if Equal_integer(t1, t3) then begin
        t111 := Int64($0000000000000001);
        t113 := t111;
      end else begin
        t112 := Int64($0000000000000000);
        t113 := t112;
      end;
      l4 := t113;
    end else begin
    end;
    t114 := Int64($000000000000001B);
    if Equal_integer(t0, t114) then begin
      if Equal_integer(t1, t3) then begin
        t115 := Int64($0000000000000001);
        t117 := t115;
      end else begin
        t116 := Int64($0000000000000000);
        t117 := t116;
      end;
      l4 := t117;
    end else begin
    end;
    t118 := Int64($000000000000001C);
    if Equal_integer(t0, t118) then begin
      if Equal_integer(t1, t3) then begin
        t119 := Int64($0000000000000001);
        t121 := t119;
      end else begin
        t120 := Int64($0000000000000000);
        t121 := t120;
      end;
      l4 := t121;
    end else begin
    end;
    t122 := Int64($000000000000001D);
    if Equal_integer(t0, t122) then begin
      if Equal_integer(t1, t3) then begin
        t123 := Int64($0000000000000001);
        t125 := t123;
      end else begin
        t124 := Int64($0000000000000000);
        t125 := t124;
      end;
      l4 := t125;
    end else begin
    end;
    t126 := Int64($000000000000001E);
    if Equal_integer(t0, t126) then begin
      if Equal_integer(t1, t3) then begin
        t127 := Int64($0000000000000001);
        t129 := t127;
      end else begin
        t128 := Int64($0000000000000000);
        t129 := t128;
      end;
      l4 := t129;
    end else begin
    end;
    t130 := Int64($000000000000001F);
    if Equal_integer(t0, t130) then begin
      if Equal_integer(t1, t3) then begin
        t131 := Int64($0000000000000001);
        t133 := t131;
      end else begin
        t132 := Int64($0000000000000000);
        t133 := t132;
      end;
      l4 := t133;
    end else begin
    end;
    t134 := Int64($0000000000000020);
    if Equal_integer(t0, t134) then begin
      if Equal_integer(t1, t3) then begin
        t135 := Int64($0000000000000001);
        t137 := t135;
      end else begin
        t136 := Int64($0000000000000000);
        t137 := t136;
      end;
      l4 := t137;
    end else begin
    end;
    t138 := Int64($0000000000000021);
    if Equal_integer(t0, t138) then begin
      if Equal_integer(t1, t3) then begin
        t139 := Int64($0000000000000001);
        t141 := t139;
      end else begin
        t140 := Int64($0000000000000000);
        t141 := t140;
      end;
      l4 := t141;
    end else begin
    end;
    t142 := Int64($0000000000000022);
    if Equal_integer(t0, t142) then begin
      if Equal_integer(t1, t3) then begin
        t143 := Int64($0000000000000001);
        t145 := t143;
      end else begin
        t144 := Int64($0000000000000000);
        t145 := t144;
      end;
      l4 := t145;
    end else begin
    end;
    t146 := Int64($0000000000000023);
    if Equal_integer(t0, t146) then begin
      if Equal_integer(t1, t3) then begin
        t147 := Int64($0000000000000001);
        t149 := t147;
      end else begin
        t148 := Int64($0000000000000000);
        t149 := t148;
      end;
      l4 := t149;
    end else begin
    end;
    t150 := Int64($0000000000000024);
    if Equal_integer(t0, t150) then begin
      if Equal_integer(t1, t3) then begin
        t151 := Int64($0000000000000001);
        t153 := t151;
      end else begin
        t152 := Int64($0000000000000000);
        t153 := t152;
      end;
      l4 := t153;
    end else begin
    end;
    t154 := Int64($0000000000000025);
    if Equal_integer(t0, t154) then begin
      if Equal_integer(t1, t3) then begin
        t155 := Int64($0000000000000001);
        t157 := t155;
      end else begin
        t156 := Int64($0000000000000000);
        t157 := t156;
      end;
      l4 := t157;
    end else begin
    end;
    t158 := Int64($0000000000000026);
    if Equal_integer(t0, t158) then begin
      if Equal_integer(t1, t3) then begin
        t159 := Int64($0000000000000001);
        t161 := t159;
      end else begin
        t160 := Int64($0000000000000000);
        t161 := t160;
      end;
      l4 := t161;
    end else begin
    end;
    t162 := Int64($0000000000000027);
    if Equal_integer(t0, t162) then begin
      if Equal_integer(t1, t3) then begin
        t163 := Int64($0000000000000001);
        t165 := t163;
      end else begin
        t164 := Int64($0000000000000000);
        t165 := t164;
      end;
      l4 := t165;
    end else begin
    end;
    t166 := Int64($0000000000000028);
    if Equal_integer(t0, t166) then begin
      if Equal_integer(t1, t3) then begin
        t167 := Int64($0000000000000001);
        t169 := t167;
      end else begin
        t168 := Int64($0000000000000000);
        t169 := t168;
      end;
      l4 := t169;
    end else begin
    end;
    t170 := Int64($0000000000000029);
    if Equal_integer(t0, t170) then begin
      if Equal_integer(t1, t3) then begin
        t171 := Int64($0000000000000001);
        t173 := t171;
      end else begin
        t172 := Int64($0000000000000000);
        t173 := t172;
      end;
      l4 := t173;
    end else begin
    end;
    t174 := Int64($000000000000002A);
    if Equal_integer(t0, t174) then begin
      if Equal_integer(t1, t3) then begin
        t175 := Int64($0000000000000001);
        t177 := t175;
      end else begin
        t176 := Int64($0000000000000000);
        t177 := t176;
      end;
      l4 := t177;
    end else begin
    end;
    t178 := Int64($000000000000002B);
    if Equal_integer(t0, t178) then begin
      if Equal_integer(t1, t3) then begin
        t179 := Int64($0000000000000001);
        t181 := t179;
      end else begin
        t180 := Int64($0000000000000000);
        t181 := t180;
      end;
      l4 := t181;
    end else begin
    end;
    t182 := Int64($000000000000002C);
    if Equal_integer(t0, t182) then begin
      if Equal_integer(t1, t3) then begin
        t183 := Int64($0000000000000001);
        t185 := t183;
      end else begin
        t184 := Int64($0000000000000000);
        t185 := t184;
      end;
      l4 := t185;
    end else begin
    end;
    t186 := Int64($000000000000002D);
    if Equal_integer(t0, t186) then begin
      if Equal_integer(t1, t3) then begin
        t187 := Int64($0000000000000001);
        t189 := t187;
      end else begin
        t188 := Int64($0000000000000000);
        t189 := t188;
      end;
      l4 := t189;
    end else begin
    end;
    t190 := Int64($000000000000002E);
    if Equal_integer(t0, t190) then begin
      if Equal_integer(t1, t3) then begin
        t191 := Int64($0000000000000001);
        t193 := t191;
      end else begin
        t192 := Int64($0000000000000000);
        t193 := t192;
      end;
      l4 := t193;
    end else begin
    end;
    t194 := Int64($000000000000002F);
    if Equal_integer(t0, t194) then begin
      if Equal_integer(t1, t3) then begin
        t195 := Int64($0000000000000001);
        t197 := t195;
      end else begin
        t196 := Int64($0000000000000000);
        t197 := t196;
      end;
      l4 := t197;
    end else begin
    end;
    t198 := Int64($0000000000000030);
    if Equal_integer(t0, t198) then begin
      if Equal_integer(t1, t3) then begin
        t199 := Int64($0000000000000001);
        t201 := t199;
      end else begin
        t200 := Int64($0000000000000000);
        t201 := t200;
      end;
      l4 := t201;
    end else begin
    end;
    t202 := Int64($0000000000000031);
    if Equal_integer(t0, t202) then begin
      if Equal_integer(t1, t3) then begin
        t203 := Int64($0000000000000001);
        t205 := t203;
      end else begin
        t204 := Int64($0000000000000000);
        t205 := t204;
      end;
      l4 := t205;
    end else begin
    end;
    t206 := Int64($0000000000000032);
    if Equal_integer(t0, t206) then begin
      if Equal_integer(t1, t3) then begin
        t207 := Int64($0000000000000001);
        t209 := t207;
      end else begin
        t208 := Int64($0000000000000000);
        t209 := t208;
      end;
      l4 := t209;
    end else begin
    end;
    t210 := Int64($0000000000000033);
    if Equal_integer(t0, t210) then begin
      if Equal_integer(t1, t3) then begin
        t211 := Int64($0000000000000001);
        t213 := t211;
      end else begin
        t212 := Int64($0000000000000000);
        t213 := t212;
      end;
      l4 := t213;
    end else begin
    end;
    t214 := Int64($0000000000000034);
    if Equal_integer(t0, t214) then begin
      if Equal_integer(t1, t3) then begin
        t215 := Int64($0000000000000001);
        t217 := t215;
      end else begin
        t216 := Int64($0000000000000000);
        t217 := t216;
      end;
      l4 := t217;
    end else begin
    end;
    t218 := Int64($0000000000000035);
    if Equal_integer(t0, t218) then begin
      if Equal_integer(t1, t3) then begin
        t219 := Int64($0000000000000001);
        t221 := t219;
      end else begin
        t220 := Int64($0000000000000000);
        t221 := t220;
      end;
      l4 := t221;
    end else begin
    end;
    t222 := Int64($0000000000000036);
    if Equal_integer(t0, t222) then begin
      if Equal_integer(t1, t3) then begin
        t223 := Int64($0000000000000001);
        t225 := t223;
      end else begin
        t224 := Int64($0000000000000000);
        t225 := t224;
      end;
      l4 := t225;
    end else begin
    end;
    t226 := Int64($0000000000000037);
    if Equal_integer(t0, t226) then begin
      if Equal_integer(t1, t3) then begin
        t227 := Int64($0000000000000001);
        t229 := t227;
      end else begin
        t228 := Int64($0000000000000000);
        t229 := t228;
      end;
      l4 := t229;
    end else begin
    end;
    t230 := Int64($0000000000000038);
    if Equal_integer(t0, t230) then begin
      if Equal_integer(t1, t3) then begin
        t231 := Int64($0000000000000001);
        t233 := t231;
      end else begin
        t232 := Int64($0000000000000000);
        t233 := t232;
      end;
      l4 := t233;
    end else begin
    end;
    t234 := Int64($0000000000000039);
    if Equal_integer(t0, t234) then begin
      if Equal_integer(t1, t3) then begin
        t235 := Int64($0000000000000001);
        t237 := t235;
      end else begin
        t236 := Int64($0000000000000000);
        t237 := t236;
      end;
      l4 := t237;
    end else begin
    end;
    t238 := Int64($000000000000003A);
    if Equal_integer(t0, t238) then begin
      if Equal_integer(t1, t3) then begin
        t239 := Int64($0000000000000001);
        t241 := t239;
      end else begin
        t240 := Int64($0000000000000000);
        t241 := t240;
      end;
      l4 := t241;
    end else begin
    end;
    t242 := Int64($000000000000003B);
    if Equal_integer(t0, t242) then begin
      if Equal_integer(t1, t3) then begin
        t243 := Int64($0000000000000001);
        t245 := t243;
      end else begin
        t244 := Int64($0000000000000000);
        t245 := t244;
      end;
      l4 := t245;
    end else begin
    end;
    t246 := Int64($000000000000003C);
    if Equal_integer(t0, t246) then begin
      if Equal_integer(t1, t3) then begin
        t247 := Int64($0000000000000001);
        t249 := t247;
      end else begin
        t248 := Int64($0000000000000000);
        t249 := t248;
      end;
      l4 := t249;
    end else begin
    end;
    t250 := Int64($000000000000003D);
    if Equal_integer(t0, t250) then begin
      if Equal_integer(t1, t3) then begin
        t251 := Int64($0000000000000001);
        t253 := t251;
      end else begin
        t252 := Int64($0000000000000000);
        t253 := t252;
      end;
      l4 := t253;
    end else begin
    end;
    t254 := Int64($000000000000003E);
    if Equal_integer(t0, t254) then begin
      if Equal_integer(t1, t3) then begin
        t255 := Int64($0000000000000001);
        t257 := t255;
      end else begin
        t256 := Int64($0000000000000000);
        t257 := t256;
      end;
      l4 := t257;
    end else begin
    end;
    t258 := Int64($000000000000003F);
    if Equal_integer(t0, t258) then begin
      if Equal_integer(t1, t3) then begin
        t259 := Int64($0000000000000001);
        t261 := t259;
      end else begin
        t260 := Int64($0000000000000000);
        t261 := t260;
      end;
      l4 := t261;
    end else begin
    end;
    t262 := Int64($0000000000000040);
    if Equal_integer(t0, t262) then begin
      if Equal_integer(t1, t3) then begin
        t263 := Int64($0000000000000001);
        t265 := t263;
      end else begin
        t264 := Int64($0000000000000000);
        t265 := t264;
      end;
      l4 := t265;
    end else begin
    end;
    t266 := Int64($0000000000000041);
    if Equal_integer(t0, t266) then begin
      if Equal_integer(t1, t3) then begin
        t267 := Int64($0000000000000001);
        t269 := t267;
      end else begin
        t268 := Int64($0000000000000000);
        t269 := t268;
      end;
      l4 := t269;
    end else begin
    end;
    t270 := Int64($0000000000000042);
    if Equal_integer(t0, t270) then begin
      if Equal_integer(t1, t3) then begin
        t271 := Int64($0000000000000001);
        t273 := t271;
      end else begin
        t272 := Int64($0000000000000000);
        t273 := t272;
      end;
      l4 := t273;
    end else begin
    end;
    t274 := Int64($0000000000000043);
    if Equal_integer(t0, t274) then begin
      if Equal_integer(t1, t3) then begin
        t275 := Int64($0000000000000001);
        t277 := t275;
      end else begin
        t276 := Int64($0000000000000000);
        t277 := t276;
      end;
      l4 := t277;
    end else begin
    end;
    t278 := Int64($0000000000000044);
    if Equal_integer(t0, t278) then begin
      if Equal_integer(t1, t3) then begin
        t279 := Int64($0000000000000001);
        t281 := t279;
      end else begin
        t280 := Int64($0000000000000000);
        t281 := t280;
      end;
      l4 := t281;
    end else begin
    end;
    t282 := Int64($0000000000000045);
    if Equal_integer(t0, t282) then begin
      if Equal_integer(t1, t3) then begin
        t283 := Int64($0000000000000001);
        t285 := t283;
      end else begin
        t284 := Int64($0000000000000000);
        t285 := t284;
      end;
      l4 := t285;
    end else begin
    end;
    t286 := Int64($0000000000000046);
    if Equal_integer(t0, t286) then begin
      if Equal_integer(t1, t3) then begin
        t287 := Int64($0000000000000001);
        t289 := t287;
      end else begin
        t288 := Int64($0000000000000000);
        t289 := t288;
      end;
      l4 := t289;
    end else begin
    end;
    t290 := Int64($0000000000000047);
    if Equal_integer(t0, t290) then begin
      if Equal_integer(t1, t3) then begin
        t291 := Int64($0000000000000001);
        t293 := t291;
      end else begin
        t292 := Int64($0000000000000000);
        t293 := t292;
      end;
      l4 := t293;
    end else begin
    end;
    t294 := Int64($0000000000000048);
    if Equal_integer(t0, t294) then begin
      if Equal_integer(t1, t3) then begin
        t295 := Int64($0000000000000001);
        t297 := t295;
      end else begin
        t296 := Int64($0000000000000000);
        t297 := t296;
      end;
      l4 := t297;
    end else begin
    end;
    t298 := Int64($0000000000000049);
    if Equal_integer(t0, t298) then begin
      if Equal_integer(t1, t3) then begin
        t299 := Int64($0000000000000001);
        t301 := t299;
      end else begin
        t300 := Int64($0000000000000000);
        t301 := t300;
      end;
      l4 := t301;
    end else begin
    end;
    t302 := Int64($000000000000004A);
    if Equal_integer(t0, t302) then begin
      if Equal_integer(t1, t3) then begin
        t303 := Int64($0000000000000001);
        t305 := t303;
      end else begin
        t304 := Int64($0000000000000000);
        t305 := t304;
      end;
      l4 := t305;
    end else begin
    end;
    t306 := Int64($000000000000004B);
    if Equal_integer(t0, t306) then begin
      if Equal_integer(t1, t3) then begin
        t307 := Int64($0000000000000001);
        t309 := t307;
      end else begin
        t308 := Int64($0000000000000000);
        t309 := t308;
      end;
      l4 := t309;
    end else begin
    end;
    t310 := Int64($000000000000004C);
    if Equal_integer(t0, t310) then begin
      if Equal_integer(t1, t3) then begin
        t311 := Int64($0000000000000001);
        t313 := t311;
      end else begin
        t312 := Int64($0000000000000000);
        t313 := t312;
      end;
      l4 := t313;
    end else begin
    end;
    t314 := Int64($000000000000004D);
    if Equal_integer(t0, t314) then begin
      if Equal_integer(t1, t3) then begin
        t315 := Int64($0000000000000001);
        t317 := t315;
      end else begin
        t316 := Int64($0000000000000000);
        t317 := t316;
      end;
      l4 := t317;
    end else begin
    end;
    t318 := Int64($000000000000004E);
    if Equal_integer(t0, t318) then begin
      if Equal_integer(t1, t3) then begin
        t319 := Int64($0000000000000001);
        t321 := t319;
      end else begin
        t320 := Int64($0000000000000000);
        t321 := t320;
      end;
      l4 := t321;
    end else begin
    end;
    t322 := Int64($000000000000004F);
    if Equal_integer(t0, t322) then begin
      if Equal_integer(t1, t3) then begin
        t323 := Int64($0000000000000001);
        t325 := t323;
      end else begin
        t324 := Int64($0000000000000000);
        t325 := t324;
      end;
      l4 := t325;
    end else begin
    end;
    t326 := Int64($0000000000000050);
    if Equal_integer(t0, t326) then begin
      if Equal_integer(t1, t3) then begin
        t327 := Int64($0000000000000001);
        t329 := t327;
      end else begin
        t328 := Int64($0000000000000000);
        t329 := t328;
      end;
      l4 := t329;
    end else begin
    end;
    t330 := Int64($0000000000000051);
    if Equal_integer(t0, t330) then begin
      if Equal_integer(t1, t3) then begin
        t331 := Int64($0000000000000001);
        t333 := t331;
      end else begin
        t332 := Int64($0000000000000000);
        t333 := t332;
      end;
      l4 := t333;
    end else begin
    end;
    t334 := Int64($0000000000000052);
    if Equal_integer(t0, t334) then begin
      if Equal_integer(t1, t3) then begin
        t335 := Int64($0000000000000001);
        t337 := t335;
      end else begin
        t336 := Int64($0000000000000000);
        t337 := t336;
      end;
      l4 := t337;
    end else begin
    end;
    t338 := Int64($0000000000000053);
    if Equal_integer(t0, t338) then begin
      if Equal_integer(t1, t3) then begin
        t339 := Int64($0000000000000001);
        t341 := t339;
      end else begin
        t340 := Int64($0000000000000000);
        t341 := t340;
      end;
      l4 := t341;
    end else begin
    end;
    t342 := Int64($0000000000000054);
    if Equal_integer(t0, t342) then begin
      if Equal_integer(t1, t3) then begin
        t343 := Int64($0000000000000001);
        t345 := t343;
      end else begin
        t344 := Int64($0000000000000000);
        t345 := t344;
      end;
      l4 := t345;
    end else begin
    end;
    t346 := Int64($0000000000000055);
    if Equal_integer(t0, t346) then begin
      if Equal_integer(t1, t3) then begin
        t347 := Int64($0000000000000001);
        t349 := t347;
      end else begin
        t348 := Int64($0000000000000000);
        t349 := t348;
      end;
      l4 := t349;
    end else begin
    end;
    t350 := Int64($0000000000000056);
    if Equal_integer(t0, t350) then begin
      if Equal_integer(t1, t3) then begin
        t351 := Int64($0000000000000001);
        t353 := t351;
      end else begin
        t352 := Int64($0000000000000000);
        t353 := t352;
      end;
      l4 := t353;
    end else begin
    end;
    t354 := Int64($0000000000000057);
    if Equal_integer(t0, t354) then begin
      if Equal_integer(t1, t3) then begin
        t355 := Int64($0000000000000001);
        t357 := t355;
      end else begin
        t356 := Int64($0000000000000000);
        t357 := t356;
      end;
      l4 := t357;
    end else begin
    end;
    t358 := Int64($0000000000000058);
    if Equal_integer(t0, t358) then begin
      if Equal_integer(t1, t3) then begin
        t359 := Int64($0000000000000001);
        t361 := t359;
      end else begin
        t360 := Int64($0000000000000000);
        t361 := t360;
      end;
      l4 := t361;
    end else begin
    end;
    t362 := Int64($0000000000000059);
    if Equal_integer(t0, t362) then begin
      if Equal_integer(t1, t3) then begin
        t363 := Int64($0000000000000001);
        t365 := t363;
      end else begin
        t364 := Int64($0000000000000000);
        t365 := t364;
      end;
      l4 := t365;
    end else begin
    end;
    t366 := Int64($000000000000005A);
    if Equal_integer(t0, t366) then begin
      if Equal_integer(t1, t3) then begin
        t367 := Int64($0000000000000001);
        t369 := t367;
      end else begin
        t368 := Int64($0000000000000000);
        t369 := t368;
      end;
      l4 := t369;
    end else begin
    end;
    t370 := Int64($000000000000005B);
    if Equal_integer(t0, t370) then begin
      if Equal_integer(t1, t3) then begin
        t371 := Int64($0000000000000001);
        t373 := t371;
      end else begin
        t372 := Int64($0000000000000000);
        t373 := t372;
      end;
      l4 := t373;
    end else begin
    end;
    t374 := Int64($000000000000005C);
    if Equal_integer(t0, t374) then begin
      if Equal_integer(t1, t3) then begin
        t375 := Int64($0000000000000001);
        t377 := t375;
      end else begin
        t376 := Int64($0000000000000000);
        t377 := t376;
      end;
      l4 := t377;
    end else begin
    end;
    t378 := Int64($000000000000005D);
    if Equal_integer(t0, t378) then begin
      if Equal_integer(t1, t3) then begin
        t379 := Int64($0000000000000001);
        t381 := t379;
      end else begin
        t380 := Int64($0000000000000000);
        t381 := t380;
      end;
      l4 := t381;
    end else begin
    end;
    t382 := Int64($000000000000005E);
    if Equal_integer(t0, t382) then begin
      if Equal_integer(t1, t3) then begin
        t383 := Int64($0000000000000001);
        t385 := t383;
      end else begin
        t384 := Int64($0000000000000000);
        t385 := t384;
      end;
      l4 := t385;
    end else begin
    end;
    t386 := Int64($000000000000005F);
    if Equal_integer(t0, t386) then begin
      if Equal_integer(t1, t3) then begin
        t387 := Int64($0000000000000001);
        t389 := t387;
      end else begin
        t388 := Int64($0000000000000000);
        t389 := t388;
      end;
      l4 := t389;
    end else begin
    end;
    t390 := Int64($0000000000000060);
    if Equal_integer(t0, t390) then begin
      if Equal_integer(t1, t3) then begin
        t391 := Int64($0000000000000001);
        t393 := t391;
      end else begin
        t392 := Int64($0000000000000000);
        t393 := t392;
      end;
      l4 := t393;
    end else begin
    end;
    t394 := Int64($0000000000000061);
    if Equal_integer(t0, t394) then begin
      if Equal_integer(t1, t3) then begin
        t395 := Int64($0000000000000001);
        t397 := t395;
      end else begin
        t396 := Int64($0000000000000000);
        t397 := t396;
      end;
      l4 := t397;
    end else begin
    end;
    t398 := Int64($0000000000000062);
    if Equal_integer(t0, t398) then begin
      if Equal_integer(t1, t3) then begin
        t399 := Int64($0000000000000001);
        t401 := t399;
      end else begin
        t400 := Int64($0000000000000000);
        t401 := t400;
      end;
      l4 := t401;
    end else begin
    end;
    t402 := Int64($0000000000000063);
    if Equal_integer(t0, t402) then begin
      if Equal_integer(t1, t3) then begin
        t403 := Int64($0000000000000001);
        t405 := t403;
      end else begin
        t404 := Int64($0000000000000000);
        t405 := t404;
      end;
      l4 := t405;
    end else begin
    end;
    t406 := Int64($0000000000000064);
    if Equal_integer(t0, t406) then begin
      if Equal_integer(t1, t3) then begin
        t407 := Int64($0000000000000001);
        t409 := t407;
      end else begin
        t408 := Int64($0000000000000000);
        t409 := t408;
      end;
      l4 := t409;
    end else begin
    end;
    t410 := Int64($0000000000000065);
    if Equal_integer(t0, t410) then begin
      if Equal_integer(t1, t3) then begin
        t411 := Int64($0000000000000001);
        t413 := t411;
      end else begin
        t412 := Int64($0000000000000000);
        t413 := t412;
      end;
      l4 := t413;
    end else begin
    end;
    t414 := Int64($0000000000000066);
    if Equal_integer(t0, t414) then begin
      if Equal_integer(t1, t3) then begin
        t415 := Int64($0000000000000001);
        t417 := t415;
      end else begin
        t416 := Int64($0000000000000000);
        t417 := t416;
      end;
      l4 := t417;
    end else begin
    end;
    t418 := Int64($0000000000000067);
    if Equal_integer(t0, t418) then begin
      if Equal_integer(t1, t3) then begin
        t419 := Int64($0000000000000001);
        t421 := t419;
      end else begin
        t420 := Int64($0000000000000000);
        t421 := t420;
      end;
      l4 := t421;
    end else begin
    end;
    t422 := Int64($0000000000000068);
    if Equal_integer(t0, t422) then begin
      if Equal_integer(t1, t3) then begin
        t423 := Int64($0000000000000001);
        t425 := t423;
      end else begin
        t424 := Int64($0000000000000000);
        t425 := t424;
      end;
      l4 := t425;
    end else begin
    end;
    t426 := Int64($0000000000000069);
    if Equal_integer(t0, t426) then begin
      if Equal_integer(t1, t3) then begin
        t427 := Int64($0000000000000001);
        t429 := t427;
      end else begin
        t428 := Int64($0000000000000000);
        t429 := t428;
      end;
      l4 := t429;
    end else begin
    end;
    t430 := Int64($000000000000006A);
    if Equal_integer(t0, t430) then begin
      if Equal_integer(t1, t3) then begin
        t431 := Int64($0000000000000001);
        t433 := t431;
      end else begin
        t432 := Int64($0000000000000000);
        t433 := t432;
      end;
      l4 := t433;
    end else begin
    end;
    t434 := Int64($000000000000006B);
    if Equal_integer(t0, t434) then begin
      if Equal_integer(t1, t3) then begin
        t435 := Int64($0000000000000001);
        t437 := t435;
      end else begin
        t436 := Int64($0000000000000000);
        t437 := t436;
      end;
      l4 := t437;
    end else begin
    end;
    t438 := Int64($000000000000006C);
    if Equal_integer(t0, t438) then begin
      if Equal_integer(t1, t3) then begin
        t439 := Int64($0000000000000001);
        t441 := t439;
      end else begin
        t440 := Int64($0000000000000000);
        t441 := t440;
      end;
      l4 := t441;
    end else begin
    end;
    t442 := Int64($000000000000006D);
    if Equal_integer(t0, t442) then begin
      if Equal_integer(t1, t3) then begin
        t443 := Int64($0000000000000001);
        t445 := t443;
      end else begin
        t444 := Int64($0000000000000000);
        t445 := t444;
      end;
      l4 := t445;
    end else begin
    end;
    t446 := Int64($000000000000006E);
    if Equal_integer(t0, t446) then begin
      if Equal_integer(t1, t3) then begin
        t447 := Int64($0000000000000001);
        t449 := t447;
      end else begin
        t448 := Int64($0000000000000000);
        t449 := t448;
      end;
      l4 := t449;
    end else begin
    end;
    t450 := Int64($000000000000006F);
    if Equal_integer(t0, t450) then begin
      if Equal_integer(t1, t3) then begin
        t451 := Int64($0000000000000001);
        t453 := t451;
      end else begin
        t452 := Int64($0000000000000000);
        t453 := t452;
      end;
      l4 := t453;
    end else begin
    end;
    t454 := Int64($0000000000000070);
    if Equal_integer(t0, t454) then begin
      if Equal_integer(t1, t3) then begin
        t455 := Int64($0000000000000001);
        t457 := t455;
      end else begin
        t456 := Int64($0000000000000000);
        t457 := t456;
      end;
      l4 := t457;
    end else begin
    end;
    t458 := Int64($0000000000000071);
    if Equal_integer(t0, t458) then begin
      if Equal_integer(t1, t3) then begin
        t459 := Int64($0000000000000001);
        t461 := t459;
      end else begin
        t460 := Int64($0000000000000000);
        t461 := t460;
      end;
      l4 := t461;
    end else begin
    end;
    t462 := Int64($0000000000000072);
    if Equal_integer(t0, t462) then begin
      if Equal_integer(t1, t3) then begin
        t463 := Int64($0000000000000001);
        t465 := t463;
      end else begin
        t464 := Int64($0000000000000000);
        t465 := t464;
      end;
      l4 := t465;
    end else begin
    end;
    t466 := Int64($0000000000000073);
    if Equal_integer(t0, t466) then begin
      if Equal_integer(t1, t3) then begin
        t467 := Int64($0000000000000001);
        t469 := t467;
      end else begin
        t468 := Int64($0000000000000000);
        t469 := t468;
      end;
      l4 := t469;
    end else begin
    end;
    t470 := Int64($0000000000000074);
    if Equal_integer(t0, t470) then begin
      if Equal_integer(t1, t3) then begin
        t471 := Int64($0000000000000001);
        t473 := t471;
      end else begin
        t472 := Int64($0000000000000000);
        t473 := t472;
      end;
      l4 := t473;
    end else begin
    end;
    t474 := Int64($0000000000000075);
    if Equal_integer(t0, t474) then begin
      if Equal_integer(t1, t3) then begin
        t475 := Int64($0000000000000001);
        t477 := t475;
      end else begin
        t476 := Int64($0000000000000000);
        t477 := t476;
      end;
      l4 := t477;
    end else begin
    end;
    t478 := Int64($0000000000000076);
    if Equal_integer(t0, t478) then begin
      if Equal_integer(t1, t3) then begin
        t479 := Int64($0000000000000001);
        t481 := t479;
      end else begin
        t480 := Int64($0000000000000000);
        t481 := t480;
      end;
      l4 := t481;
    end else begin
    end;
    t482 := Int64($0000000000000077);
    if Equal_integer(t0, t482) then begin
      if Equal_integer(t1, t3) then begin
        t483 := Int64($0000000000000001);
        t485 := t483;
      end else begin
        t484 := Int64($0000000000000000);
        t485 := t484;
      end;
      l4 := t485;
    end else begin
    end;
    t486 := Int64($0000000000000078);
    if Equal_integer(t0, t486) then begin
      if Equal_integer(t1, t3) then begin
        t487 := Int64($0000000000000001);
        t489 := t487;
      end else begin
        t488 := Int64($0000000000000000);
        t489 := t488;
      end;
      l4 := t489;
    end else begin
    end;
    t490 := Int64($0000000000000079);
    if Equal_integer(t0, t490) then begin
      if Equal_integer(t1, t3) then begin
        t491 := Int64($0000000000000001);
        t493 := t491;
      end else begin
        t492 := Int64($0000000000000000);
        t493 := t492;
      end;
      l4 := t493;
    end else begin
    end;
    t494 := Int64($000000000000007A);
    if Equal_integer(t0, t494) then begin
      if Equal_integer(t1, t3) then begin
        t495 := Int64($0000000000000001);
        t497 := t495;
      end else begin
        t496 := Int64($0000000000000000);
        t497 := t496;
      end;
      l4 := t497;
    end else begin
    end;
    t498 := Int64($000000000000007B);
    if Equal_integer(t0, t498) then begin
      if Equal_integer(t1, t3) then begin
        t499 := Int64($0000000000000001);
        t501 := t499;
      end else begin
        t500 := Int64($0000000000000000);
        t501 := t500;
      end;
      l4 := t501;
    end else begin
    end;
    t502 := Int64($000000000000007C);
    if Equal_integer(t0, t502) then begin
      if Equal_integer(t1, t3) then begin
        t503 := Int64($0000000000000001);
        t505 := t503;
      end else begin
        t504 := Int64($0000000000000000);
        t505 := t504;
      end;
      l4 := t505;
    end else begin
    end;
    t506 := Int64($000000000000007D);
    if Equal_integer(t0, t506) then begin
      if Equal_integer(t1, t3) then begin
        t507 := Int64($0000000000000001);
        t509 := t507;
      end else begin
        t508 := Int64($0000000000000000);
        t509 := t508;
      end;
      l4 := t509;
    end else begin
    end;
    t510 := Int64($000000000000007E);
    if Equal_integer(t0, t510) then begin
      if Equal_integer(t1, t3) then begin
        t511 := Int64($0000000000000001);
        t513 := t511;
      end else begin
        t512 := Int64($0000000000000000);
        t513 := t512;
      end;
      l4 := t513;
    end else begin
    end;
    t514 := Int64($000000000000007F);
    if Equal_integer(t0, t514) then begin
      if Equal_integer(t1, t3) then begin
        t515 := Int64($0000000000000001);
        t517 := t515;
      end else begin
        t516 := Int64($0000000000000000);
        t517 := t516;
      end;
      l4 := t517;
    end else begin
    end;
  end else begin
  end;
  t518 := l4;
  Leave_call;
  Result := t518;
  Exit;
end;

function f1(l0: Int64; l1: Int64; l2: Int64; l3: Int64; l4: Int64; l5: Int64): Int64;
var
  l6: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t3 := l3;
  t4 := l4;
  t5 := l5;
  t6 := Int64($0000000000000000);
  l6 := t6;
  if Equal_integer(t0, t3) then begin
    t7 := Int64($0000000000000001);
    l6 := t7;
    t8 := Int64($0000000000000000);
    if Equal_integer(t0, t8) then begin
      t9 := f0(t1, t2, t4, t5);
      l6 := t9;
    end else begin
    end;
    t10 := Int64($0000000000000001);
    if Equal_integer(t0, t10) then begin
      t11 := f0(t1, t2, t4, t5);
      l6 := t11;
    end else begin
    end;
    t12 := Int64($0000000000000002);
    if Equal_integer(t0, t12) then begin
      t13 := f0(t1, t2, t4, t5);
      l6 := t13;
    end else begin
    end;
    t14 := Int64($0000000000000003);
    if Equal_integer(t0, t14) then begin
      t15 := f0(t1, t2, t4, t5);
      l6 := t15;
    end else begin
    end;
    t16 := Int64($0000000000000004);
    if Equal_integer(t0, t16) then begin
      t17 := f0(t1, t2, t4, t5);
      l6 := t17;
    end else begin
    end;
    t18 := Int64($0000000000000005);
    if Equal_integer(t0, t18) then begin
      t19 := f0(t1, t2, t4, t5);
      l6 := t19;
    end else begin
    end;
    t20 := Int64($0000000000000006);
    if Equal_integer(t0, t20) then begin
      t21 := f0(t1, t2, t4, t5);
      l6 := t21;
    end else begin
    end;
    t22 := Int64($0000000000000007);
    if Equal_integer(t0, t22) then begin
      t23 := f0(t1, t2, t4, t5);
      l6 := t23;
    end else begin
    end;
    t24 := Int64($0000000000000008);
    if Equal_integer(t0, t24) then begin
      t25 := f0(t1, t2, t4, t5);
      l6 := t25;
    end else begin
    end;
    t26 := Int64($0000000000000009);
    if Equal_integer(t0, t26) then begin
      t27 := f0(t1, t2, t4, t5);
      l6 := t27;
    end else begin
    end;
    t28 := Int64($000000000000000A);
    if Equal_integer(t0, t28) then begin
      t29 := f0(t1, t2, t4, t5);
      l6 := t29;
    end else begin
    end;
    t30 := Int64($000000000000000B);
    if Equal_integer(t0, t30) then begin
      t31 := f0(t1, t2, t4, t5);
      l6 := t31;
    end else begin
    end;
    t32 := Int64($000000000000000C);
    if Equal_integer(t0, t32) then begin
      t33 := f0(t1, t2, t4, t5);
      l6 := t33;
    end else begin
    end;
    t34 := Int64($000000000000000D);
    if Equal_integer(t0, t34) then begin
      t35 := f0(t1, t2, t4, t5);
      l6 := t35;
    end else begin
    end;
    t36 := Int64($000000000000000E);
    if Equal_integer(t0, t36) then begin
      t37 := f0(t1, t2, t4, t5);
      l6 := t37;
    end else begin
    end;
    t38 := Int64($000000000000000F);
    if Equal_integer(t0, t38) then begin
      t39 := f0(t1, t2, t4, t5);
      l6 := t39;
    end else begin
    end;
    t40 := Int64($0000000000000010);
    if Equal_integer(t0, t40) then begin
      t41 := f0(t1, t2, t4, t5);
      l6 := t41;
    end else begin
    end;
    t42 := Int64($0000000000000011);
    if Equal_integer(t0, t42) then begin
      t43 := f0(t1, t2, t4, t5);
      l6 := t43;
    end else begin
    end;
    t44 := Int64($0000000000000012);
    if Equal_integer(t0, t44) then begin
      t45 := f0(t1, t2, t4, t5);
      l6 := t45;
    end else begin
    end;
    t46 := Int64($0000000000000013);
    if Equal_integer(t0, t46) then begin
      t47 := f0(t1, t2, t4, t5);
      l6 := t47;
    end else begin
    end;
    t48 := Int64($0000000000000014);
    if Equal_integer(t0, t48) then begin
      t49 := f0(t1, t2, t4, t5);
      l6 := t49;
    end else begin
    end;
    t50 := Int64($0000000000000015);
    if Equal_integer(t0, t50) then begin
      t51 := f0(t1, t2, t4, t5);
      l6 := t51;
    end else begin
    end;
    t52 := Int64($0000000000000016);
    if Equal_integer(t0, t52) then begin
      t53 := f0(t1, t2, t4, t5);
      l6 := t53;
    end else begin
    end;
    t54 := Int64($0000000000000017);
    if Equal_integer(t0, t54) then begin
      t55 := f0(t1, t2, t4, t5);
      l6 := t55;
    end else begin
    end;
    t56 := Int64($0000000000000018);
    if Equal_integer(t0, t56) then begin
      t57 := f0(t1, t2, t4, t5);
      l6 := t57;
    end else begin
    end;
    t58 := Int64($0000000000000019);
    if Equal_integer(t0, t58) then begin
      t59 := f0(t1, t2, t4, t5);
      l6 := t59;
    end else begin
    end;
    t60 := Int64($000000000000001A);
    if Equal_integer(t0, t60) then begin
      t61 := f0(t1, t2, t4, t5);
      l6 := t61;
    end else begin
    end;
    t62 := Int64($000000000000001B);
    if Equal_integer(t0, t62) then begin
      t63 := f0(t1, t2, t4, t5);
      l6 := t63;
    end else begin
    end;
    t64 := Int64($000000000000001C);
    if Equal_integer(t0, t64) then begin
      t65 := f0(t1, t2, t4, t5);
      l6 := t65;
    end else begin
    end;
    t66 := Int64($000000000000001D);
    if Equal_integer(t0, t66) then begin
      t67 := f0(t1, t2, t4, t5);
      l6 := t67;
    end else begin
    end;
    t68 := Int64($000000000000001E);
    if Equal_integer(t0, t68) then begin
      t69 := f0(t1, t2, t4, t5);
      l6 := t69;
    end else begin
    end;
    t70 := Int64($000000000000001F);
    if Equal_integer(t0, t70) then begin
      t71 := f0(t1, t2, t4, t5);
      l6 := t71;
    end else begin
    end;
    t72 := Int64($0000000000000020);
    if Equal_integer(t0, t72) then begin
      t73 := f0(t1, t2, t4, t5);
      l6 := t73;
    end else begin
    end;
    t74 := Int64($0000000000000021);
    if Equal_integer(t0, t74) then begin
      t75 := f0(t1, t2, t4, t5);
      l6 := t75;
    end else begin
    end;
    t76 := Int64($0000000000000022);
    if Equal_integer(t0, t76) then begin
      t77 := f0(t1, t2, t4, t5);
      l6 := t77;
    end else begin
    end;
    t78 := Int64($0000000000000023);
    if Equal_integer(t0, t78) then begin
      t79 := f0(t1, t2, t4, t5);
      l6 := t79;
    end else begin
    end;
    t80 := Int64($0000000000000024);
    if Equal_integer(t0, t80) then begin
      t81 := f0(t1, t2, t4, t5);
      l6 := t81;
    end else begin
    end;
    t82 := Int64($0000000000000025);
    if Equal_integer(t0, t82) then begin
      t83 := f0(t1, t2, t4, t5);
      l6 := t83;
    end else begin
    end;
    t84 := Int64($0000000000000026);
    if Equal_integer(t0, t84) then begin
      t85 := f0(t1, t2, t4, t5);
      l6 := t85;
    end else begin
    end;
    t86 := Int64($0000000000000027);
    if Equal_integer(t0, t86) then begin
      t87 := f0(t1, t2, t4, t5);
      l6 := t87;
    end else begin
    end;
    t88 := Int64($0000000000000028);
    if Equal_integer(t0, t88) then begin
      t89 := f0(t1, t2, t4, t5);
      l6 := t89;
    end else begin
    end;
    t90 := Int64($0000000000000029);
    if Equal_integer(t0, t90) then begin
      t91 := f0(t1, t2, t4, t5);
      l6 := t91;
    end else begin
    end;
    t92 := Int64($000000000000002A);
    if Equal_integer(t0, t92) then begin
      t93 := f0(t1, t2, t4, t5);
      l6 := t93;
    end else begin
    end;
    t94 := Int64($000000000000002B);
    if Equal_integer(t0, t94) then begin
      t95 := f0(t1, t2, t4, t5);
      l6 := t95;
    end else begin
    end;
    t96 := Int64($000000000000002C);
    if Equal_integer(t0, t96) then begin
      t97 := f0(t1, t2, t4, t5);
      l6 := t97;
    end else begin
    end;
    t98 := Int64($000000000000002D);
    if Equal_integer(t0, t98) then begin
      t99 := f0(t1, t2, t4, t5);
      l6 := t99;
    end else begin
    end;
    t100 := Int64($000000000000002E);
    if Equal_integer(t0, t100) then begin
      t101 := f0(t1, t2, t4, t5);
      l6 := t101;
    end else begin
    end;
    t102 := Int64($000000000000002F);
    if Equal_integer(t0, t102) then begin
      t103 := f0(t1, t2, t4, t5);
      l6 := t103;
    end else begin
    end;
    t104 := Int64($0000000000000030);
    if Equal_integer(t0, t104) then begin
      t105 := f0(t1, t2, t4, t5);
      l6 := t105;
    end else begin
    end;
    t106 := Int64($0000000000000031);
    if Equal_integer(t0, t106) then begin
      t107 := f0(t1, t2, t4, t5);
      l6 := t107;
    end else begin
    end;
    t108 := Int64($0000000000000032);
    if Equal_integer(t0, t108) then begin
      t109 := f0(t1, t2, t4, t5);
      l6 := t109;
    end else begin
    end;
    t110 := Int64($0000000000000033);
    if Equal_integer(t0, t110) then begin
      t111 := f0(t1, t2, t4, t5);
      l6 := t111;
    end else begin
    end;
    t112 := Int64($0000000000000034);
    if Equal_integer(t0, t112) then begin
      t113 := f0(t1, t2, t4, t5);
      l6 := t113;
    end else begin
    end;
    t114 := Int64($0000000000000035);
    if Equal_integer(t0, t114) then begin
      t115 := f0(t1, t2, t4, t5);
      l6 := t115;
    end else begin
    end;
    t116 := Int64($0000000000000036);
    if Equal_integer(t0, t116) then begin
      t117 := f0(t1, t2, t4, t5);
      l6 := t117;
    end else begin
    end;
    t118 := Int64($0000000000000037);
    if Equal_integer(t0, t118) then begin
      t119 := f0(t1, t2, t4, t5);
      l6 := t119;
    end else begin
    end;
    t120 := Int64($0000000000000038);
    if Equal_integer(t0, t120) then begin
      t121 := f0(t1, t2, t4, t5);
      l6 := t121;
    end else begin
    end;
    t122 := Int64($0000000000000039);
    if Equal_integer(t0, t122) then begin
      t123 := f0(t1, t2, t4, t5);
      l6 := t123;
    end else begin
    end;
    t124 := Int64($000000000000003A);
    if Equal_integer(t0, t124) then begin
      t125 := f0(t1, t2, t4, t5);
      l6 := t125;
    end else begin
    end;
    t126 := Int64($000000000000003B);
    if Equal_integer(t0, t126) then begin
      t127 := f0(t1, t2, t4, t5);
      l6 := t127;
    end else begin
    end;
    t128 := Int64($000000000000003C);
    if Equal_integer(t0, t128) then begin
      t129 := f0(t1, t2, t4, t5);
      l6 := t129;
    end else begin
    end;
    t130 := Int64($000000000000003D);
    if Equal_integer(t0, t130) then begin
      t131 := f0(t1, t2, t4, t5);
      l6 := t131;
    end else begin
    end;
    t132 := Int64($000000000000003E);
    if Equal_integer(t0, t132) then begin
      t133 := f0(t1, t2, t4, t5);
      l6 := t133;
    end else begin
    end;
    t134 := Int64($000000000000003F);
    if Equal_integer(t0, t134) then begin
      t135 := f0(t1, t2, t4, t5);
      l6 := t135;
    end else begin
    end;
    t136 := Int64($0000000000000040);
    if Equal_integer(t0, t136) then begin
      t137 := f0(t1, t2, t4, t5);
      l6 := t137;
    end else begin
    end;
    t138 := Int64($0000000000000041);
    if Equal_integer(t0, t138) then begin
      t139 := f0(t1, t2, t4, t5);
      l6 := t139;
    end else begin
    end;
    t140 := Int64($0000000000000042);
    if Equal_integer(t0, t140) then begin
      t141 := f0(t1, t2, t4, t5);
      l6 := t141;
    end else begin
    end;
    t142 := Int64($0000000000000043);
    if Equal_integer(t0, t142) then begin
      t143 := f0(t1, t2, t4, t5);
      l6 := t143;
    end else begin
    end;
    t144 := Int64($0000000000000044);
    if Equal_integer(t0, t144) then begin
      t145 := f0(t1, t2, t4, t5);
      l6 := t145;
    end else begin
    end;
    t146 := Int64($0000000000000045);
    if Equal_integer(t0, t146) then begin
      t147 := f0(t1, t2, t4, t5);
      l6 := t147;
    end else begin
    end;
    t148 := Int64($0000000000000046);
    if Equal_integer(t0, t148) then begin
      t149 := f0(t1, t2, t4, t5);
      l6 := t149;
    end else begin
    end;
    t150 := Int64($0000000000000047);
    if Equal_integer(t0, t150) then begin
      t151 := f0(t1, t2, t4, t5);
      l6 := t151;
    end else begin
    end;
    t152 := Int64($0000000000000048);
    if Equal_integer(t0, t152) then begin
      t153 := f0(t1, t2, t4, t5);
      l6 := t153;
    end else begin
    end;
    t154 := Int64($0000000000000049);
    if Equal_integer(t0, t154) then begin
      t155 := f0(t1, t2, t4, t5);
      l6 := t155;
    end else begin
    end;
    t156 := Int64($000000000000004A);
    if Equal_integer(t0, t156) then begin
      t157 := f0(t1, t2, t4, t5);
      l6 := t157;
    end else begin
    end;
    t158 := Int64($000000000000004B);
    if Equal_integer(t0, t158) then begin
      t159 := f0(t1, t2, t4, t5);
      l6 := t159;
    end else begin
    end;
    t160 := Int64($000000000000004C);
    if Equal_integer(t0, t160) then begin
      t161 := f0(t1, t2, t4, t5);
      l6 := t161;
    end else begin
    end;
    t162 := Int64($000000000000004D);
    if Equal_integer(t0, t162) then begin
      t163 := f0(t1, t2, t4, t5);
      l6 := t163;
    end else begin
    end;
    t164 := Int64($000000000000004E);
    if Equal_integer(t0, t164) then begin
      t165 := f0(t1, t2, t4, t5);
      l6 := t165;
    end else begin
    end;
    t166 := Int64($000000000000004F);
    if Equal_integer(t0, t166) then begin
      t167 := f0(t1, t2, t4, t5);
      l6 := t167;
    end else begin
    end;
    t168 := Int64($0000000000000050);
    if Equal_integer(t0, t168) then begin
      t169 := f0(t1, t2, t4, t5);
      l6 := t169;
    end else begin
    end;
    t170 := Int64($0000000000000051);
    if Equal_integer(t0, t170) then begin
      t171 := f0(t1, t2, t4, t5);
      l6 := t171;
    end else begin
    end;
    t172 := Int64($0000000000000052);
    if Equal_integer(t0, t172) then begin
      t173 := f0(t1, t2, t4, t5);
      l6 := t173;
    end else begin
    end;
    t174 := Int64($0000000000000053);
    if Equal_integer(t0, t174) then begin
      t175 := f0(t1, t2, t4, t5);
      l6 := t175;
    end else begin
    end;
    t176 := Int64($0000000000000054);
    if Equal_integer(t0, t176) then begin
      t177 := f0(t1, t2, t4, t5);
      l6 := t177;
    end else begin
    end;
    t178 := Int64($0000000000000055);
    if Equal_integer(t0, t178) then begin
      t179 := f0(t1, t2, t4, t5);
      l6 := t179;
    end else begin
    end;
    t180 := Int64($0000000000000056);
    if Equal_integer(t0, t180) then begin
      t181 := f0(t1, t2, t4, t5);
      l6 := t181;
    end else begin
    end;
    t182 := Int64($0000000000000057);
    if Equal_integer(t0, t182) then begin
      t183 := f0(t1, t2, t4, t5);
      l6 := t183;
    end else begin
    end;
    t184 := Int64($0000000000000058);
    if Equal_integer(t0, t184) then begin
      t185 := f0(t1, t2, t4, t5);
      l6 := t185;
    end else begin
    end;
    t186 := Int64($0000000000000059);
    if Equal_integer(t0, t186) then begin
      t187 := f0(t1, t2, t4, t5);
      l6 := t187;
    end else begin
    end;
    t188 := Int64($000000000000005A);
    if Equal_integer(t0, t188) then begin
      t189 := f0(t1, t2, t4, t5);
      l6 := t189;
    end else begin
    end;
    t190 := Int64($000000000000005B);
    if Equal_integer(t0, t190) then begin
      t191 := f0(t1, t2, t4, t5);
      l6 := t191;
    end else begin
    end;
    t192 := Int64($000000000000005C);
    if Equal_integer(t0, t192) then begin
      t193 := f0(t1, t2, t4, t5);
      l6 := t193;
    end else begin
    end;
    t194 := Int64($000000000000005D);
    if Equal_integer(t0, t194) then begin
      t195 := f0(t1, t2, t4, t5);
      l6 := t195;
    end else begin
    end;
    t196 := Int64($000000000000005E);
    if Equal_integer(t0, t196) then begin
      t197 := f0(t1, t2, t4, t5);
      l6 := t197;
    end else begin
    end;
    t198 := Int64($000000000000005F);
    if Equal_integer(t0, t198) then begin
      t199 := f0(t1, t2, t4, t5);
      l6 := t199;
    end else begin
    end;
    t200 := Int64($0000000000000060);
    if Equal_integer(t0, t200) then begin
      t201 := f0(t1, t2, t4, t5);
      l6 := t201;
    end else begin
    end;
    t202 := Int64($0000000000000061);
    if Equal_integer(t0, t202) then begin
      t203 := f0(t1, t2, t4, t5);
      l6 := t203;
    end else begin
    end;
    t204 := Int64($0000000000000062);
    if Equal_integer(t0, t204) then begin
      t205 := f0(t1, t2, t4, t5);
      l6 := t205;
    end else begin
    end;
    t206 := Int64($0000000000000063);
    if Equal_integer(t0, t206) then begin
      t207 := f0(t1, t2, t4, t5);
      l6 := t207;
    end else begin
    end;
    t208 := Int64($0000000000000064);
    if Equal_integer(t0, t208) then begin
      t209 := f0(t1, t2, t4, t5);
      l6 := t209;
    end else begin
    end;
    t210 := Int64($0000000000000065);
    if Equal_integer(t0, t210) then begin
      t211 := f0(t1, t2, t4, t5);
      l6 := t211;
    end else begin
    end;
    t212 := Int64($0000000000000066);
    if Equal_integer(t0, t212) then begin
      t213 := f0(t1, t2, t4, t5);
      l6 := t213;
    end else begin
    end;
    t214 := Int64($0000000000000067);
    if Equal_integer(t0, t214) then begin
      t215 := f0(t1, t2, t4, t5);
      l6 := t215;
    end else begin
    end;
    t216 := Int64($0000000000000068);
    if Equal_integer(t0, t216) then begin
      t217 := f0(t1, t2, t4, t5);
      l6 := t217;
    end else begin
    end;
    t218 := Int64($0000000000000069);
    if Equal_integer(t0, t218) then begin
      t219 := f0(t1, t2, t4, t5);
      l6 := t219;
    end else begin
    end;
    t220 := Int64($000000000000006A);
    if Equal_integer(t0, t220) then begin
      t221 := f0(t1, t2, t4, t5);
      l6 := t221;
    end else begin
    end;
    t222 := Int64($000000000000006B);
    if Equal_integer(t0, t222) then begin
      t223 := f0(t1, t2, t4, t5);
      l6 := t223;
    end else begin
    end;
    t224 := Int64($000000000000006C);
    if Equal_integer(t0, t224) then begin
      t225 := f0(t1, t2, t4, t5);
      l6 := t225;
    end else begin
    end;
    t226 := Int64($000000000000006D);
    if Equal_integer(t0, t226) then begin
      t227 := f0(t1, t2, t4, t5);
      l6 := t227;
    end else begin
    end;
    t228 := Int64($000000000000006E);
    if Equal_integer(t0, t228) then begin
      t229 := f0(t1, t2, t4, t5);
      l6 := t229;
    end else begin
    end;
    t230 := Int64($000000000000006F);
    if Equal_integer(t0, t230) then begin
      t231 := f0(t1, t2, t4, t5);
      l6 := t231;
    end else begin
    end;
    t232 := Int64($0000000000000070);
    if Equal_integer(t0, t232) then begin
      t233 := f0(t1, t2, t4, t5);
      l6 := t233;
    end else begin
    end;
    t234 := Int64($0000000000000071);
    if Equal_integer(t0, t234) then begin
      t235 := f0(t1, t2, t4, t5);
      l6 := t235;
    end else begin
    end;
    t236 := Int64($0000000000000072);
    if Equal_integer(t0, t236) then begin
      t237 := f0(t1, t2, t4, t5);
      l6 := t237;
    end else begin
    end;
    t238 := Int64($0000000000000073);
    if Equal_integer(t0, t238) then begin
      t239 := f0(t1, t2, t4, t5);
      l6 := t239;
    end else begin
    end;
    t240 := Int64($0000000000000074);
    if Equal_integer(t0, t240) then begin
      t241 := f0(t1, t2, t4, t5);
      l6 := t241;
    end else begin
    end;
    t242 := Int64($0000000000000075);
    if Equal_integer(t0, t242) then begin
      t243 := f0(t1, t2, t4, t5);
      l6 := t243;
    end else begin
    end;
    t244 := Int64($0000000000000076);
    if Equal_integer(t0, t244) then begin
      t245 := f0(t1, t2, t4, t5);
      l6 := t245;
    end else begin
    end;
    t246 := Int64($0000000000000077);
    if Equal_integer(t0, t246) then begin
      t247 := f0(t1, t2, t4, t5);
      l6 := t247;
    end else begin
    end;
    t248 := Int64($0000000000000078);
    if Equal_integer(t0, t248) then begin
      t249 := f0(t1, t2, t4, t5);
      l6 := t249;
    end else begin
    end;
    t250 := Int64($0000000000000079);
    if Equal_integer(t0, t250) then begin
      t251 := f0(t1, t2, t4, t5);
      l6 := t251;
    end else begin
    end;
    t252 := Int64($000000000000007A);
    if Equal_integer(t0, t252) then begin
      t253 := f0(t1, t2, t4, t5);
      l6 := t253;
    end else begin
    end;
    t254 := Int64($000000000000007B);
    if Equal_integer(t0, t254) then begin
      t255 := f0(t1, t2, t4, t5);
      l6 := t255;
    end else begin
    end;
    t256 := Int64($000000000000007C);
    if Equal_integer(t0, t256) then begin
      t257 := f0(t1, t2, t4, t5);
      l6 := t257;
    end else begin
    end;
    t258 := Int64($000000000000007D);
    if Equal_integer(t0, t258) then begin
      t259 := f0(t1, t2, t4, t5);
      l6 := t259;
    end else begin
    end;
    t260 := Int64($000000000000007E);
    if Equal_integer(t0, t260) then begin
      t261 := f0(t1, t2, t4, t5);
      l6 := t261;
    end else begin
    end;
    t262 := Int64($000000000000007F);
    if Equal_integer(t0, t262) then begin
      t263 := f0(t1, t2, t4, t5);
      l6 := t263;
    end else begin
    end;
  end else begin
  end;
  t264 := l6;
  Leave_call;
  Result := t264;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'eq');
  Set_string_lit(1, 'ne');
  t0 := Int64($000000000000007F);
  t1 := Int64($000000000000007F);
  t2 := Int64($0000000000000007);
  g0 := t0;
  g1 := t1;
  g2 := t2;
  t3 := Int64($000000000000007F);
  t4 := Int64($000000000000007F);
  t5 := Int64($0000000000000007);
  g3 := t3;
  g4 := t4;
  g5 := t5;
  t6 := Int64($000000000000007F);
  t7 := Int64($000000000000007E);
  t8 := Int64($0000000000000007);
  g6 := t6;
  g7 := t7;
  g8 := t8;
  t9 := Int64($000000000000007F);
  t10 := Int64($000000000000007F);
  t11 := Int64($0000000000000007);
  t12 := Int64($000000000000007F);
  t13 := Int64($000000000000007F);
  t14 := Int64($0000000000000007);
  t15 := f1(t9, t10, t11, t12, t13, t14);
  t16 := Int64($0000000000000000);
  if Not_equal_integer(t15, t16) then begin
    t17 := Int64($0000000000000000);
    t19 := t17;
  end else begin
    t18 := Int64($0000000000000001);
    t19 := t18;
  end;
  Print_string_newline(t19);
  t20 := Int64($000000000000007F);
  t21 := Int64($000000000000007F);
  t22 := Int64($0000000000000007);
  t23 := Int64($000000000000007F);
  t24 := Int64($000000000000007E);
  t25 := Int64($0000000000000007);
  t26 := f1(t20, t21, t22, t23, t24, t25);
  t27 := Int64($0000000000000000);
  if Not_equal_integer(t26, t27) then begin
    t28 := Int64($0000000000000000);
    t30 := t28;
  end else begin
    t29 := Int64($0000000000000001);
    t30 := t29;
  end;
  Print_string_newline(t30);
  t31 := Int64($000000000000007F);
  t32 := Int64($000000000000007F);
  t33 := Int64($0000000000000007);
  t34 := Int64($000000000000007F);
  t35 := Int64($000000000000007E);
  t36 := Int64($0000000000000007);
  t37 := f1(t31, t32, t33, t34, t35, t36);
  t38 := Int64($0000000000000000);
  if Equal_integer(t37, t38) then begin
    t39 := Int64($0000000000000001);
    t41 := t39;
  end else begin
    t40 := Int64($0000000000000000);
    t41 := t40;
  end;
  t42 := Int64($0000000000000000);
  if Not_equal_integer(t41, t42) then begin
    t43 := Int64($0000000000000001);
    t45 := t43;
  end else begin
    t44 := Int64($0000000000000000);
    t45 := t44;
  end;
  Print_string_newline(t45);
end.
