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
function f0(l0: Int64): Int64; forward;
function f1(l0: Int64): Int64; forward;
function f2(l0: Int64): Int64; forward;
function f3(l0: Int64): Int64; forward;
function f4(l0: Int64): Int64; forward;
function f5(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Greater_signed(t0, t1) then begin
    t2 := Int64($0000000000000002);
    t4 := t2;
  end else begin
    t3 := l0;
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  if Greater_equal_signed(t0, t1) then begin
    t2 := l0;
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000001);
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

function f2(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_signed(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000000);
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

function f3(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_equal_signed(t0, t1) then begin
    t2 := l0;
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000002);
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

function f4(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000000);
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

function f5(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Not_equal_integer(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t4 := t2;
  end else begin
    t3 := Int64($0000000000000000);
    t4 := t3;
  end;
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
  t593: Int64;
  t594: Int64;
  t595: Int64;
  t596: Int64;
  t597: Int64;
  t598: Int64;
  t599: Int64;
  t600: Int64;
  t601: Int64;
  t602: Int64;
  t603: Int64;
  t604: Int64;
  t605: Int64;
  t606: Int64;
  t607: Int64;
  t608: Int64;
  t609: Int64;
  t610: Int64;
  t611: Int64;
  t612: Int64;
  t613: Int64;
  t614: Int64;
  t615: Int64;
  t616: Int64;
  t617: Int64;
  t618: Int64;
  t619: Int64;
  t620: Int64;
  t621: Int64;
  t622: Int64;
  t623: Int64;
  t624: Int64;
  t625: Int64;
  t626: Int64;
  t627: Int64;
  t628: Int64;
  t629: Int64;
  t630: Int64;
  t631: Int64;
  t632: Int64;
  t633: Int64;
  t634: Int64;
  t635: Int64;
  t636: Int64;
  t637: Int64;
  t638: Int64;
  t639: Int64;
  t640: Int64;
  t641: Int64;
  t642: Int64;
  t643: Int64;
  t644: Int64;
  t645: Int64;
  t646: Int64;
  t647: Int64;
  t648: Int64;
  t649: Int64;
  t650: Int64;
  t651: Int64;
  t652: Int64;
  t653: Int64;
  t654: Int64;
  t655: Int64;
  t656: Int64;
  t657: Int64;
  t658: Int64;
  t659: Int64;
  t660: Int64;
  t661: Int64;
  t662: Int64;
  t663: Int64;
  t664: Int64;
  t665: Int64;
  t666: Int64;
  t667: Int64;
  t668: Int64;
  t669: Int64;
  t670: Int64;
  t671: Int64;
  t672: Int64;
  t673: Int64;
  t674: Int64;
  t675: Int64;
  t676: Int64;
  t677: Int64;
  t678: Int64;
  t679: Int64;
  t680: Int64;
  t681: Int64;
  t682: Int64;
  t683: Int64;
  t684: Int64;
  t685: Int64;
  t686: Int64;
  t687: Int64;
  t688: Int64;
  t689: Int64;
  t690: Int64;
  t691: Int64;
  t692: Int64;
  t693: Int64;
  t694: Int64;
  t695: Int64;
  t696: Int64;
  t697: Int64;
  t698: Int64;
  t699: Int64;
  t700: Int64;
  t701: Int64;
  t702: Int64;
  t703: Int64;
  t704: Int64;
  t705: Int64;
  t706: Int64;
  t707: Int64;
  t708: Int64;
  t709: Int64;
  t710: Int64;
  t711: Int64;
  t712: Int64;
  t713: Int64;
  t714: Int64;
  t715: Int64;
  t716: Int64;
  t717: Int64;
  t718: Int64;
  t719: Int64;
  t720: Int64;
  t721: Int64;
  t722: Int64;
  t723: Int64;
  t724: Int64;
  t725: Int64;
  t726: Int64;
  t727: Int64;
  t728: Int64;
  t729: Int64;
  t730: Int64;
  t731: Int64;
  t732: Int64;
  t733: Int64;
  t734: Int64;
  t735: Int64;
  t736: Int64;
  t737: Int64;
  t738: Int64;
  t739: Int64;
  t740: Int64;
  t741: Int64;
  t742: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($0000000000000003);
  g2 := t2;
  t3 := Int64($0000000000000007);
  g3 := t3;
  t4 := Int64($0000000000000003);
  g4 := t4;
  t5 := Int64($7FFFFFFFFFFFFFFF);
  g5 := t5;
  t6 := Int64($0000000000000000);
  g6 := t6;
  t7 := Int64($0000000000000000);
  t8 := Int64($7FFFFFFFFFFFFFFF);
  t9 := Subtract_i64(t7, t8, 'kava: i64 overflow'#10, 1);
  t10 := Int64($0000000000000001);
  t11 := Subtract_i64(t9, t10, 'kava: i64 overflow'#10, 1);
  g7 := t11;
  t12 := Int64($0000000000000003);
  t13 := Int64($0000000000000007);
  if not (Less_signed(t12, t13)) then begin
    Diagnostic_text('kava: expect failed (line 14, column 1): got ');
    Diagnostic_signed(t12);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t13);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t14 := Int64($0000000000000003);
  t15 := Int64($0000000000000007);
  if not (Less_equal_signed(t14, t15)) then begin
    Diagnostic_text('kava: expect failed (line 15, column 1): got ');
    Diagnostic_signed(t14);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t15);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t16 := Int64($0000000000000007);
  t17 := Int64($0000000000000003);
  if not (Greater_signed(t16, t17)) then begin
    Diagnostic_text('kava: expect failed (line 16, column 1): got ');
    Diagnostic_signed(t16);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t17);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t18 := Int64($0000000000000007);
  t19 := Int64($0000000000000003);
  if not (Greater_equal_signed(t18, t19)) then begin
    Diagnostic_text('kava: expect failed (line 17, column 1): got ');
    Diagnostic_signed(t18);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t19);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t20 := Int64($0000000000000003);
  t21 := Int64($0000000000000007);
  if not (Not_equal_integer(t20, t21)) then begin
    Diagnostic_text('kava: expect failed (line 18, column 1): got ');
    Diagnostic_signed(t20);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t21);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t22 := Int64($0000000000000003);
  t23 := Int64($0000000000000003);
  if not (Equal_integer(t22, t23)) then begin
    Diagnostic_text('kava: expect failed (line 19, column 1): got ');
    Diagnostic_signed(t22);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t23);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t24 := Int64($0000000000000003);
  t25 := Int64($0000000000000003);
  if not (Less_equal_signed(t24, t25)) then begin
    Diagnostic_text('kava: expect failed (line 20, column 1): got ');
    Diagnostic_signed(t24);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t25);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := Int64($0000000000000003);
  t27 := Int64($0000000000000003);
  if not (Greater_equal_signed(t26, t27)) then begin
    Diagnostic_text('kava: expect failed (line 21, column 1): got ');
    Diagnostic_signed(t26);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t27);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t28 := g7;
  t29 := Int64($7FFFFFFFFFFFFFFF);
  if not (Less_signed(t28, t29)) then begin
    Diagnostic_text('kava: expect failed (line 22, column 1): got ');
    Diagnostic_signed(t28);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t29);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t30 := Int64($7FFFFFFFFFFFFFFF);
  t31 := g7;
  if not (Greater_signed(t30, t31)) then begin
    Diagnostic_text('kava: expect failed (line 23, column 1): got ');
    Diagnostic_signed(t30);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t31);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t32 := g7;
  t33 := g7;
  if not (Less_equal_signed(t32, t33)) then begin
    Diagnostic_text('kava: expect failed (line 24, column 1): got ');
    Diagnostic_signed(t32);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t33);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t34 := Int64($7FFFFFFFFFFFFFFF);
  t35 := Int64($7FFFFFFFFFFFFFFF);
  if not (Greater_equal_signed(t34, t35)) then begin
    Diagnostic_text('kava: expect failed (line 25, column 1): got ');
    Diagnostic_signed(t34);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t35);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t36 := Int64($7FFFFFFFFFFFFFFF);
  t37 := Int64($7FFFFFFFFFFFFFFF);
  if not (Less_equal_signed(t36, t37)) then begin
    Diagnostic_text('kava: expect failed (line 26, column 1): got ');
    Diagnostic_signed(t36);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t37);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t38 := g7;
  t39 := Int64($7FFFFFFFFFFFFFFF);
  if not (Not_equal_integer(t38, t39)) then begin
    Diagnostic_text('kava: expect failed (line 27, column 1): got ');
    Diagnostic_signed(t38);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t39);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t40 := g7;
  t41 := Int64($7FFFFFFFFFFFFFFF);
  if not (Less_equal_signed(t40, t41)) then begin
    Diagnostic_text('kava: expect failed (line 28, column 1): got ');
    Diagnostic_signed(t40);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t41);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t42 := Int64($7FFFFFFFFFFFFFFF);
  t43 := g7;
  if not (Greater_equal_signed(t42, t43)) then begin
    Diagnostic_text('kava: expect failed (line 29, column 1): got ');
    Diagnostic_signed(t42);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t43);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t44 := Int64($7FFFFFFFFFFFFFFF);
  t45 := Int64($7FFFFFFFFFFFFFFF);
  if not (Equal_integer(t44, t45)) then begin
    Diagnostic_text('kava: expect failed (line 30, column 1): got ');
    Diagnostic_signed(t44);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t45);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t46 := Int64($0000000000000003);
  t47 := Int64($0000000000000007);
  if Greater_signed(t46, t47) then begin
    t48 := g0;
    t49 := Int64($0000000000000001);
    t50 := Add_i64(t48, t49, 'kava: i64 overflow'#10, 1);
    g0 := t50;
  end else begin
  end;
  t51 := Int64($0000000000000003);
  t52 := Int64($0000000000000007);
  if Greater_equal_signed(t51, t52) then begin
    t53 := g0;
    t54 := Int64($0000000000000001);
    t55 := Add_i64(t53, t54, 'kava: i64 overflow'#10, 1);
    g0 := t55;
  end else begin
  end;
  t56 := Int64($0000000000000007);
  t57 := Int64($0000000000000003);
  if Less_signed(t56, t57) then begin
    t58 := g0;
    t59 := Int64($0000000000000001);
    t60 := Add_i64(t58, t59, 'kava: i64 overflow'#10, 1);
    g0 := t60;
  end else begin
  end;
  t61 := Int64($0000000000000007);
  t62 := Int64($0000000000000003);
  if Less_equal_signed(t61, t62) then begin
    t63 := g0;
    t64 := Int64($0000000000000001);
    t65 := Add_i64(t63, t64, 'kava: i64 overflow'#10, 1);
    g0 := t65;
  end else begin
  end;
  t66 := Int64($0000000000000003);
  t67 := Int64($0000000000000007);
  if Equal_integer(t66, t67) then begin
    t68 := g0;
    t69 := Int64($0000000000000001);
    t70 := Add_i64(t68, t69, 'kava: i64 overflow'#10, 1);
    g0 := t70;
  end else begin
  end;
  t71 := Int64($0000000000000003);
  t72 := Int64($0000000000000003);
  if Not_equal_integer(t71, t72) then begin
    t73 := g0;
    t74 := Int64($0000000000000001);
    t75 := Add_i64(t73, t74, 'kava: i64 overflow'#10, 1);
    g0 := t75;
  end else begin
  end;
  t76 := Int64($0000000000000003);
  t77 := Int64($0000000000000003);
  if Less_signed(t76, t77) then begin
    t78 := g0;
    t79 := Int64($0000000000000001);
    t80 := Add_i64(t78, t79, 'kava: i64 overflow'#10, 1);
    g0 := t80;
  end else begin
  end;
  t81 := Int64($0000000000000003);
  t82 := Int64($0000000000000003);
  if Greater_signed(t81, t82) then begin
    t83 := g0;
    t84 := Int64($0000000000000001);
    t85 := Add_i64(t83, t84, 'kava: i64 overflow'#10, 1);
    g0 := t85;
  end else begin
  end;
  t86 := Int64($7FFFFFFFFFFFFFFF);
  t87 := g7;
  if Less_signed(t86, t87) then begin
    t88 := g0;
    t89 := Int64($0000000000000001);
    t90 := Add_i64(t88, t89, 'kava: i64 overflow'#10, 1);
    g0 := t90;
  end else begin
  end;
  t91 := g7;
  t92 := Int64($7FFFFFFFFFFFFFFF);
  if Greater_signed(t91, t92) then begin
    t93 := g0;
    t94 := Int64($0000000000000001);
    t95 := Add_i64(t93, t94, 'kava: i64 overflow'#10, 1);
    g0 := t95;
  end else begin
  end;
  t96 := Int64($7FFFFFFFFFFFFFFF);
  t97 := g7;
  if Equal_integer(t96, t97) then begin
    t98 := g0;
    t99 := Int64($0000000000000001);
    t100 := Add_i64(t98, t99, 'kava: i64 overflow'#10, 1);
    g0 := t100;
  end else begin
  end;
  t101 := Int64($7FFFFFFFFFFFFFFF);
  t102 := g7;
  if Less_equal_signed(t101, t102) then begin
    t103 := g0;
    t104 := Int64($0000000000000001);
    t105 := Add_i64(t103, t104, 'kava: i64 overflow'#10, 1);
    g0 := t105;
  end else begin
  end;
  t106 := g7;
  t107 := Int64($7FFFFFFFFFFFFFFF);
  if Greater_equal_signed(t106, t107) then begin
    t108 := g0;
    t109 := Int64($0000000000000001);
    t110 := Add_i64(t108, t109, 'kava: i64 overflow'#10, 1);
    g0 := t110;
  end else begin
  end;
  t111 := Int64($0000000000000003);
  t112 := Int64($0000000000000007);
  if Less_signed(t111, t112) then begin
    t113 := g1;
    t114 := Int64($0000000000000001);
    t115 := Add_i64(t113, t114, 'kava: i64 overflow'#10, 1);
    g1 := t115;
  end else begin
    t116 := g0;
    t117 := Int64($0000000000000001);
    t118 := Add_i64(t116, t117, 'kava: i64 overflow'#10, 1);
    g0 := t118;
  end;
  t119 := Int64($0000000000000003);
  g8 := t119;
  t120 := Int64($0000000000000007);
  g9 := t120;
  t121 := Int64($0000000000000003);
  g10 := t121;
  t122 := Int64($000000007FFFFFFF);
  g11 := t122;
  t123 := Int64($0000000000000000);
  g12 := t123;
  t124 := g12;
  t125 := g11;
  t126 := Subtract_narrow(t124, t125, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  t127 := Int64($0000000000000001);
  t128 := Subtract_narrow(t126, t127, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  g13 := t128;
  t129 := g8;
  t130 := g9;
  if not (Less_signed(t129, t130)) then begin
    Diagnostic_text('kava: expect failed (line 83, column 1): got ');
    Diagnostic_signed(t129);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t130);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t131 := g8;
  t132 := g9;
  if not (Less_equal_signed(t131, t132)) then begin
    Diagnostic_text('kava: expect failed (line 84, column 1): got ');
    Diagnostic_signed(t131);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t132);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t133 := g9;
  t134 := g8;
  if not (Greater_signed(t133, t134)) then begin
    Diagnostic_text('kava: expect failed (line 85, column 1): got ');
    Diagnostic_signed(t133);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t134);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t135 := g9;
  t136 := g8;
  if not (Greater_equal_signed(t135, t136)) then begin
    Diagnostic_text('kava: expect failed (line 86, column 1): got ');
    Diagnostic_signed(t135);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t136);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t137 := g8;
  t138 := g9;
  if not (Not_equal_integer(t137, t138)) then begin
    Diagnostic_text('kava: expect failed (line 87, column 1): got ');
    Diagnostic_signed(t137);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t138);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t139 := g8;
  t140 := g10;
  if not (Equal_integer(t139, t140)) then begin
    Diagnostic_text('kava: expect failed (line 88, column 1): got ');
    Diagnostic_signed(t139);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t140);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t141 := g8;
  t142 := g10;
  if not (Less_equal_signed(t141, t142)) then begin
    Diagnostic_text('kava: expect failed (line 89, column 1): got ');
    Diagnostic_signed(t141);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t142);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t143 := g8;
  t144 := g10;
  if not (Greater_equal_signed(t143, t144)) then begin
    Diagnostic_text('kava: expect failed (line 90, column 1): got ');
    Diagnostic_signed(t143);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t144);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t145 := g13;
  t146 := g11;
  if not (Less_signed(t145, t146)) then begin
    Diagnostic_text('kava: expect failed (line 91, column 1): got ');
    Diagnostic_signed(t145);
    Diagnostic_text(', expected < ');
    Diagnostic_signed(t146);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t147 := g11;
  t148 := g13;
  if not (Greater_signed(t147, t148)) then begin
    Diagnostic_text('kava: expect failed (line 92, column 1): got ');
    Diagnostic_signed(t147);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t148);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t149 := g13;
  t150 := g13;
  if not (Less_equal_signed(t149, t150)) then begin
    Diagnostic_text('kava: expect failed (line 93, column 1): got ');
    Diagnostic_signed(t149);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t150);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t151 := g11;
  t152 := g11;
  if not (Greater_equal_signed(t151, t152)) then begin
    Diagnostic_text('kava: expect failed (line 94, column 1): got ');
    Diagnostic_signed(t151);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t152);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t153 := g11;
  t154 := g11;
  if not (Less_equal_signed(t153, t154)) then begin
    Diagnostic_text('kava: expect failed (line 95, column 1): got ');
    Diagnostic_signed(t153);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t154);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t155 := g13;
  t156 := g11;
  if not (Not_equal_integer(t155, t156)) then begin
    Diagnostic_text('kava: expect failed (line 96, column 1): got ');
    Diagnostic_signed(t155);
    Diagnostic_text(', expected != ');
    Diagnostic_signed(t156);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t157 := g13;
  t158 := g11;
  if not (Less_equal_signed(t157, t158)) then begin
    Diagnostic_text('kava: expect failed (line 97, column 1): got ');
    Diagnostic_signed(t157);
    Diagnostic_text(', expected <= ');
    Diagnostic_signed(t158);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t159 := g11;
  t160 := g13;
  if not (Greater_equal_signed(t159, t160)) then begin
    Diagnostic_text('kava: expect failed (line 98, column 1): got ');
    Diagnostic_signed(t159);
    Diagnostic_text(', expected >= ');
    Diagnostic_signed(t160);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t161 := g11;
  t162 := Int64($000000007FFFFFFF);
  if not (Equal_integer(t161, t162)) then begin
    Diagnostic_text('kava: expect failed (line 99, column 1): got ');
    Diagnostic_signed(t161);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t162);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t163 := g8;
  t164 := g9;
  if Greater_signed(t163, t164) then begin
    t165 := g0;
    t166 := Int64($0000000000000001);
    t167 := Add_i64(t165, t166, 'kava: i64 overflow'#10, 1);
    g0 := t167;
  end else begin
  end;
  t168 := g8;
  t169 := g9;
  if Greater_equal_signed(t168, t169) then begin
    t170 := g0;
    t171 := Int64($0000000000000001);
    t172 := Add_i64(t170, t171, 'kava: i64 overflow'#10, 1);
    g0 := t172;
  end else begin
  end;
  t173 := g9;
  t174 := g8;
  if Less_signed(t173, t174) then begin
    t175 := g0;
    t176 := Int64($0000000000000001);
    t177 := Add_i64(t175, t176, 'kava: i64 overflow'#10, 1);
    g0 := t177;
  end else begin
  end;
  t178 := g9;
  t179 := g8;
  if Less_equal_signed(t178, t179) then begin
    t180 := g0;
    t181 := Int64($0000000000000001);
    t182 := Add_i64(t180, t181, 'kava: i64 overflow'#10, 1);
    g0 := t182;
  end else begin
  end;
  t183 := g8;
  t184 := g9;
  if Equal_integer(t183, t184) then begin
    t185 := g0;
    t186 := Int64($0000000000000001);
    t187 := Add_i64(t185, t186, 'kava: i64 overflow'#10, 1);
    g0 := t187;
  end else begin
  end;
  t188 := g8;
  t189 := g10;
  if Not_equal_integer(t188, t189) then begin
    t190 := g0;
    t191 := Int64($0000000000000001);
    t192 := Add_i64(t190, t191, 'kava: i64 overflow'#10, 1);
    g0 := t192;
  end else begin
  end;
  t193 := g8;
  t194 := g10;
  if Less_signed(t193, t194) then begin
    t195 := g0;
    t196 := Int64($0000000000000001);
    t197 := Add_i64(t195, t196, 'kava: i64 overflow'#10, 1);
    g0 := t197;
  end else begin
  end;
  t198 := g8;
  t199 := g10;
  if Greater_signed(t198, t199) then begin
    t200 := g0;
    t201 := Int64($0000000000000001);
    t202 := Add_i64(t200, t201, 'kava: i64 overflow'#10, 1);
    g0 := t202;
  end else begin
  end;
  t203 := g11;
  t204 := g13;
  if Less_signed(t203, t204) then begin
    t205 := g0;
    t206 := Int64($0000000000000001);
    t207 := Add_i64(t205, t206, 'kava: i64 overflow'#10, 1);
    g0 := t207;
  end else begin
  end;
  t208 := g13;
  t209 := g11;
  if Greater_signed(t208, t209) then begin
    t210 := g0;
    t211 := Int64($0000000000000001);
    t212 := Add_i64(t210, t211, 'kava: i64 overflow'#10, 1);
    g0 := t212;
  end else begin
  end;
  t213 := g11;
  t214 := g13;
  if Equal_integer(t213, t214) then begin
    t215 := g0;
    t216 := Int64($0000000000000001);
    t217 := Add_i64(t215, t216, 'kava: i64 overflow'#10, 1);
    g0 := t217;
  end else begin
  end;
  t218 := g11;
  t219 := g13;
  if Less_equal_signed(t218, t219) then begin
    t220 := g0;
    t221 := Int64($0000000000000001);
    t222 := Add_i64(t220, t221, 'kava: i64 overflow'#10, 1);
    g0 := t222;
  end else begin
  end;
  t223 := g13;
  t224 := g11;
  if Greater_equal_signed(t223, t224) then begin
    t225 := g0;
    t226 := Int64($0000000000000001);
    t227 := Add_i64(t225, t226, 'kava: i64 overflow'#10, 1);
    g0 := t227;
  end else begin
  end;
  t228 := g8;
  t229 := g9;
  if Less_signed(t228, t229) then begin
    t230 := g1;
    t231 := Int64($0000000000000001);
    t232 := Add_i64(t230, t231, 'kava: i64 overflow'#10, 1);
    g1 := t232;
  end else begin
    t233 := g0;
    t234 := Int64($0000000000000001);
    t235 := Add_i64(t233, t234, 'kava: i64 overflow'#10, 1);
    g0 := t235;
  end;
  t236 := Int64($0000000000000003);
  g14 := t236;
  t237 := Int64($0000000000000007);
  g15 := t237;
  t238 := Int64($0000000000000003);
  g16 := t238;
  t239 := Int64($FFFFFFFFFFFFFFFF);
  g17 := t239;
  t240 := Int64($0000000000000000);
  g18 := t240;
  t241 := g14;
  t242 := g15;
  if not (Less_unsigned(t241, t242)) then begin
    Diagnostic_text('kava: expect failed (line 151, column 1): got ');
    Diagnostic_unsigned(t241);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t242);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t243 := g14;
  t244 := g15;
  if not (Less_equal_unsigned(t243, t244)) then begin
    Diagnostic_text('kava: expect failed (line 152, column 1): got ');
    Diagnostic_unsigned(t243);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t244);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t245 := g15;
  t246 := g14;
  if not (Greater_unsigned(t245, t246)) then begin
    Diagnostic_text('kava: expect failed (line 153, column 1): got ');
    Diagnostic_unsigned(t245);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t246);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t247 := g15;
  t248 := g14;
  if not (Greater_equal_unsigned(t247, t248)) then begin
    Diagnostic_text('kava: expect failed (line 154, column 1): got ');
    Diagnostic_unsigned(t247);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t248);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t249 := g14;
  t250 := g15;
  if not (Not_equal_integer(t249, t250)) then begin
    Diagnostic_text('kava: expect failed (line 155, column 1): got ');
    Diagnostic_unsigned(t249);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t250);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t251 := g14;
  t252 := g16;
  if not (Equal_integer(t251, t252)) then begin
    Diagnostic_text('kava: expect failed (line 156, column 1): got ');
    Diagnostic_unsigned(t251);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t252);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t253 := g14;
  t254 := g16;
  if not (Less_equal_unsigned(t253, t254)) then begin
    Diagnostic_text('kava: expect failed (line 157, column 1): got ');
    Diagnostic_unsigned(t253);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t254);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t255 := g14;
  t256 := g16;
  if not (Greater_equal_unsigned(t255, t256)) then begin
    Diagnostic_text('kava: expect failed (line 158, column 1): got ');
    Diagnostic_unsigned(t255);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t256);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t257 := g18;
  t258 := g17;
  if not (Less_unsigned(t257, t258)) then begin
    Diagnostic_text('kava: expect failed (line 159, column 1): got ');
    Diagnostic_unsigned(t257);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t258);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t259 := g17;
  t260 := g18;
  if not (Greater_unsigned(t259, t260)) then begin
    Diagnostic_text('kava: expect failed (line 160, column 1): got ');
    Diagnostic_unsigned(t259);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t260);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t261 := g18;
  t262 := g18;
  if not (Less_equal_unsigned(t261, t262)) then begin
    Diagnostic_text('kava: expect failed (line 161, column 1): got ');
    Diagnostic_unsigned(t261);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t262);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t263 := g17;
  t264 := g17;
  if not (Greater_equal_unsigned(t263, t264)) then begin
    Diagnostic_text('kava: expect failed (line 162, column 1): got ');
    Diagnostic_unsigned(t263);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t264);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t265 := g17;
  t266 := g17;
  if not (Less_equal_unsigned(t265, t266)) then begin
    Diagnostic_text('kava: expect failed (line 163, column 1): got ');
    Diagnostic_unsigned(t265);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t266);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t267 := g18;
  t268 := g17;
  if not (Not_equal_integer(t267, t268)) then begin
    Diagnostic_text('kava: expect failed (line 164, column 1): got ');
    Diagnostic_unsigned(t267);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t268);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t269 := g14;
  t270 := g17;
  if not (Less_unsigned(t269, t270)) then begin
    Diagnostic_text('kava: expect failed (line 165, column 1): got ');
    Diagnostic_unsigned(t269);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t270);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t271 := g17;
  t272 := g14;
  if not (Greater_unsigned(t271, t272)) then begin
    Diagnostic_text('kava: expect failed (line 166, column 1): got ');
    Diagnostic_unsigned(t271);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t272);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t273 := g17;
  t274 := g14;
  if not (Greater_equal_unsigned(t273, t274)) then begin
    Diagnostic_text('kava: expect failed (line 167, column 1): got ');
    Diagnostic_unsigned(t273);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t274);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t275 := g17;
  t276 := Int64($FFFFFFFFFFFFFFFF);
  if not (Equal_integer(t275, t276)) then begin
    Diagnostic_text('kava: expect failed (line 168, column 1): got ');
    Diagnostic_unsigned(t275);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t276);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t277 := g14;
  t278 := g15;
  if Greater_unsigned(t277, t278) then begin
    t279 := g0;
    t280 := Int64($0000000000000001);
    t281 := Add_i64(t279, t280, 'kava: i64 overflow'#10, 1);
    g0 := t281;
  end else begin
  end;
  t282 := g14;
  t283 := g15;
  if Greater_equal_unsigned(t282, t283) then begin
    t284 := g0;
    t285 := Int64($0000000000000001);
    t286 := Add_i64(t284, t285, 'kava: i64 overflow'#10, 1);
    g0 := t286;
  end else begin
  end;
  t287 := g15;
  t288 := g14;
  if Less_unsigned(t287, t288) then begin
    t289 := g0;
    t290 := Int64($0000000000000001);
    t291 := Add_i64(t289, t290, 'kava: i64 overflow'#10, 1);
    g0 := t291;
  end else begin
  end;
  t292 := g15;
  t293 := g14;
  if Less_equal_unsigned(t292, t293) then begin
    t294 := g0;
    t295 := Int64($0000000000000001);
    t296 := Add_i64(t294, t295, 'kava: i64 overflow'#10, 1);
    g0 := t296;
  end else begin
  end;
  t297 := g14;
  t298 := g15;
  if Equal_integer(t297, t298) then begin
    t299 := g0;
    t300 := Int64($0000000000000001);
    t301 := Add_i64(t299, t300, 'kava: i64 overflow'#10, 1);
    g0 := t301;
  end else begin
  end;
  t302 := g14;
  t303 := g16;
  if Not_equal_integer(t302, t303) then begin
    t304 := g0;
    t305 := Int64($0000000000000001);
    t306 := Add_i64(t304, t305, 'kava: i64 overflow'#10, 1);
    g0 := t306;
  end else begin
  end;
  t307 := g14;
  t308 := g16;
  if Less_unsigned(t307, t308) then begin
    t309 := g0;
    t310 := Int64($0000000000000001);
    t311 := Add_i64(t309, t310, 'kava: i64 overflow'#10, 1);
    g0 := t311;
  end else begin
  end;
  t312 := g14;
  t313 := g16;
  if Greater_unsigned(t312, t313) then begin
    t314 := g0;
    t315 := Int64($0000000000000001);
    t316 := Add_i64(t314, t315, 'kava: i64 overflow'#10, 1);
    g0 := t316;
  end else begin
  end;
  t317 := g17;
  t318 := g18;
  if Less_unsigned(t317, t318) then begin
    t319 := g0;
    t320 := Int64($0000000000000001);
    t321 := Add_i64(t319, t320, 'kava: i64 overflow'#10, 1);
    g0 := t321;
  end else begin
  end;
  t322 := g18;
  t323 := g17;
  if Greater_unsigned(t322, t323) then begin
    t324 := g0;
    t325 := Int64($0000000000000001);
    t326 := Add_i64(t324, t325, 'kava: i64 overflow'#10, 1);
    g0 := t326;
  end else begin
  end;
  t327 := g17;
  t328 := g18;
  if Equal_integer(t327, t328) then begin
    t329 := g0;
    t330 := Int64($0000000000000001);
    t331 := Add_i64(t329, t330, 'kava: i64 overflow'#10, 1);
    g0 := t331;
  end else begin
  end;
  t332 := g17;
  t333 := g14;
  if Less_unsigned(t332, t333) then begin
    t334 := g0;
    t335 := Int64($0000000000000001);
    t336 := Add_i64(t334, t335, 'kava: i64 overflow'#10, 1);
    g0 := t336;
  end else begin
  end;
  t337 := g17;
  t338 := g14;
  if Less_equal_unsigned(t337, t338) then begin
    t339 := g0;
    t340 := Int64($0000000000000001);
    t341 := Add_i64(t339, t340, 'kava: i64 overflow'#10, 1);
    g0 := t341;
  end else begin
  end;
  t342 := g14;
  t343 := g15;
  if Less_unsigned(t342, t343) then begin
    t344 := g1;
    t345 := Int64($0000000000000001);
    t346 := Add_i64(t344, t345, 'kava: i64 overflow'#10, 1);
    g1 := t346;
  end else begin
    t347 := g0;
    t348 := Int64($0000000000000001);
    t349 := Add_i64(t347, t348, 'kava: i64 overflow'#10, 1);
    g0 := t349;
  end;
  t350 := Int64($0000000000000003);
  g19 := t350;
  t351 := Int64($0000000000000007);
  g20 := t351;
  t352 := Int64($0000000000000003);
  g21 := t352;
  t353 := Int64($00000000FFFFFFFF);
  g22 := t353;
  t354 := Int64($0000000000000000);
  g23 := t354;
  t355 := g19;
  t356 := g20;
  if not (Less_unsigned(t355, t356)) then begin
    Diagnostic_text('kava: expect failed (line 220, column 1): got ');
    Diagnostic_unsigned(t355);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t356);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t357 := g19;
  t358 := g20;
  if not (Less_equal_unsigned(t357, t358)) then begin
    Diagnostic_text('kava: expect failed (line 221, column 1): got ');
    Diagnostic_unsigned(t357);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t358);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t359 := g20;
  t360 := g19;
  if not (Greater_unsigned(t359, t360)) then begin
    Diagnostic_text('kava: expect failed (line 222, column 1): got ');
    Diagnostic_unsigned(t359);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t360);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t361 := g20;
  t362 := g19;
  if not (Greater_equal_unsigned(t361, t362)) then begin
    Diagnostic_text('kava: expect failed (line 223, column 1): got ');
    Diagnostic_unsigned(t361);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t362);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t363 := g19;
  t364 := g20;
  if not (Not_equal_integer(t363, t364)) then begin
    Diagnostic_text('kava: expect failed (line 224, column 1): got ');
    Diagnostic_unsigned(t363);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t364);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t365 := g19;
  t366 := g21;
  if not (Equal_integer(t365, t366)) then begin
    Diagnostic_text('kava: expect failed (line 225, column 1): got ');
    Diagnostic_unsigned(t365);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t366);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t367 := g19;
  t368 := g21;
  if not (Less_equal_unsigned(t367, t368)) then begin
    Diagnostic_text('kava: expect failed (line 226, column 1): got ');
    Diagnostic_unsigned(t367);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t368);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t369 := g19;
  t370 := g21;
  if not (Greater_equal_unsigned(t369, t370)) then begin
    Diagnostic_text('kava: expect failed (line 227, column 1): got ');
    Diagnostic_unsigned(t369);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t370);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t371 := g23;
  t372 := g22;
  if not (Less_unsigned(t371, t372)) then begin
    Diagnostic_text('kava: expect failed (line 228, column 1): got ');
    Diagnostic_unsigned(t371);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t372);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t373 := g22;
  t374 := g23;
  if not (Greater_unsigned(t373, t374)) then begin
    Diagnostic_text('kava: expect failed (line 229, column 1): got ');
    Diagnostic_unsigned(t373);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t374);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t375 := g23;
  t376 := g23;
  if not (Less_equal_unsigned(t375, t376)) then begin
    Diagnostic_text('kava: expect failed (line 230, column 1): got ');
    Diagnostic_unsigned(t375);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t376);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t377 := g22;
  t378 := g22;
  if not (Greater_equal_unsigned(t377, t378)) then begin
    Diagnostic_text('kava: expect failed (line 231, column 1): got ');
    Diagnostic_unsigned(t377);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t378);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t379 := g22;
  t380 := g22;
  if not (Less_equal_unsigned(t379, t380)) then begin
    Diagnostic_text('kava: expect failed (line 232, column 1): got ');
    Diagnostic_unsigned(t379);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t380);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t381 := g23;
  t382 := g22;
  if not (Not_equal_integer(t381, t382)) then begin
    Diagnostic_text('kava: expect failed (line 233, column 1): got ');
    Diagnostic_unsigned(t381);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t382);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t383 := g19;
  t384 := g22;
  if not (Less_unsigned(t383, t384)) then begin
    Diagnostic_text('kava: expect failed (line 234, column 1): got ');
    Diagnostic_unsigned(t383);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t384);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t385 := g22;
  t386 := g19;
  if not (Greater_unsigned(t385, t386)) then begin
    Diagnostic_text('kava: expect failed (line 235, column 1): got ');
    Diagnostic_unsigned(t385);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t386);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t387 := g22;
  t388 := g19;
  if not (Greater_equal_unsigned(t387, t388)) then begin
    Diagnostic_text('kava: expect failed (line 236, column 1): got ');
    Diagnostic_unsigned(t387);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t388);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t389 := g22;
  t390 := Int64($00000000FFFFFFFF);
  if not (Equal_integer(t389, t390)) then begin
    Diagnostic_text('kava: expect failed (line 237, column 1): got ');
    Diagnostic_unsigned(t389);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t390);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t391 := g19;
  t392 := g20;
  if Greater_unsigned(t391, t392) then begin
    t393 := g0;
    t394 := Int64($0000000000000001);
    t395 := Add_i64(t393, t394, 'kava: i64 overflow'#10, 1);
    g0 := t395;
  end else begin
  end;
  t396 := g19;
  t397 := g20;
  if Greater_equal_unsigned(t396, t397) then begin
    t398 := g0;
    t399 := Int64($0000000000000001);
    t400 := Add_i64(t398, t399, 'kava: i64 overflow'#10, 1);
    g0 := t400;
  end else begin
  end;
  t401 := g20;
  t402 := g19;
  if Less_unsigned(t401, t402) then begin
    t403 := g0;
    t404 := Int64($0000000000000001);
    t405 := Add_i64(t403, t404, 'kava: i64 overflow'#10, 1);
    g0 := t405;
  end else begin
  end;
  t406 := g20;
  t407 := g19;
  if Less_equal_unsigned(t406, t407) then begin
    t408 := g0;
    t409 := Int64($0000000000000001);
    t410 := Add_i64(t408, t409, 'kava: i64 overflow'#10, 1);
    g0 := t410;
  end else begin
  end;
  t411 := g19;
  t412 := g20;
  if Equal_integer(t411, t412) then begin
    t413 := g0;
    t414 := Int64($0000000000000001);
    t415 := Add_i64(t413, t414, 'kava: i64 overflow'#10, 1);
    g0 := t415;
  end else begin
  end;
  t416 := g19;
  t417 := g21;
  if Not_equal_integer(t416, t417) then begin
    t418 := g0;
    t419 := Int64($0000000000000001);
    t420 := Add_i64(t418, t419, 'kava: i64 overflow'#10, 1);
    g0 := t420;
  end else begin
  end;
  t421 := g19;
  t422 := g21;
  if Less_unsigned(t421, t422) then begin
    t423 := g0;
    t424 := Int64($0000000000000001);
    t425 := Add_i64(t423, t424, 'kava: i64 overflow'#10, 1);
    g0 := t425;
  end else begin
  end;
  t426 := g19;
  t427 := g21;
  if Greater_unsigned(t426, t427) then begin
    t428 := g0;
    t429 := Int64($0000000000000001);
    t430 := Add_i64(t428, t429, 'kava: i64 overflow'#10, 1);
    g0 := t430;
  end else begin
  end;
  t431 := g22;
  t432 := g23;
  if Less_unsigned(t431, t432) then begin
    t433 := g0;
    t434 := Int64($0000000000000001);
    t435 := Add_i64(t433, t434, 'kava: i64 overflow'#10, 1);
    g0 := t435;
  end else begin
  end;
  t436 := g23;
  t437 := g22;
  if Greater_unsigned(t436, t437) then begin
    t438 := g0;
    t439 := Int64($0000000000000001);
    t440 := Add_i64(t438, t439, 'kava: i64 overflow'#10, 1);
    g0 := t440;
  end else begin
  end;
  t441 := g22;
  t442 := g23;
  if Equal_integer(t441, t442) then begin
    t443 := g0;
    t444 := Int64($0000000000000001);
    t445 := Add_i64(t443, t444, 'kava: i64 overflow'#10, 1);
    g0 := t445;
  end else begin
  end;
  t446 := g22;
  t447 := g19;
  if Less_unsigned(t446, t447) then begin
    t448 := g0;
    t449 := Int64($0000000000000001);
    t450 := Add_i64(t448, t449, 'kava: i64 overflow'#10, 1);
    g0 := t450;
  end else begin
  end;
  t451 := g22;
  t452 := g19;
  if Less_equal_unsigned(t451, t452) then begin
    t453 := g0;
    t454 := Int64($0000000000000001);
    t455 := Add_i64(t453, t454, 'kava: i64 overflow'#10, 1);
    g0 := t455;
  end else begin
  end;
  t456 := g19;
  t457 := g20;
  if Less_unsigned(t456, t457) then begin
    t458 := g1;
    t459 := Int64($0000000000000001);
    t460 := Add_i64(t458, t459, 'kava: i64 overflow'#10, 1);
    g1 := t460;
  end else begin
    t461 := g0;
    t462 := Int64($0000000000000001);
    t463 := Add_i64(t461, t462, 'kava: i64 overflow'#10, 1);
    g0 := t463;
  end;
  t464 := Int64($0000000000000003);
  g24 := t464;
  t465 := Int64($0000000000000007);
  g25 := t465;
  t466 := Int64($0000000000000003);
  g26 := t466;
  t467 := Int64($00000000000000FF);
  g27 := t467;
  t468 := Int64($0000000000000000);
  g28 := t468;
  t469 := g24;
  t470 := g25;
  if not (Less_unsigned(t469, t470)) then begin
    Diagnostic_text('kava: expect failed (line 289, column 1): got ');
    Diagnostic_unsigned(t469);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t470);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t471 := g24;
  t472 := g25;
  if not (Less_equal_unsigned(t471, t472)) then begin
    Diagnostic_text('kava: expect failed (line 290, column 1): got ');
    Diagnostic_unsigned(t471);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t472);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t473 := g25;
  t474 := g24;
  if not (Greater_unsigned(t473, t474)) then begin
    Diagnostic_text('kava: expect failed (line 291, column 1): got ');
    Diagnostic_unsigned(t473);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t474);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t475 := g25;
  t476 := g24;
  if not (Greater_equal_unsigned(t475, t476)) then begin
    Diagnostic_text('kava: expect failed (line 292, column 1): got ');
    Diagnostic_unsigned(t475);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t476);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t477 := g24;
  t478 := g25;
  if not (Not_equal_integer(t477, t478)) then begin
    Diagnostic_text('kava: expect failed (line 293, column 1): got ');
    Diagnostic_unsigned(t477);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t478);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t479 := g24;
  t480 := g26;
  if not (Equal_integer(t479, t480)) then begin
    Diagnostic_text('kava: expect failed (line 294, column 1): got ');
    Diagnostic_unsigned(t479);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t480);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t481 := g24;
  t482 := g26;
  if not (Less_equal_unsigned(t481, t482)) then begin
    Diagnostic_text('kava: expect failed (line 295, column 1): got ');
    Diagnostic_unsigned(t481);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t482);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t483 := g24;
  t484 := g26;
  if not (Greater_equal_unsigned(t483, t484)) then begin
    Diagnostic_text('kava: expect failed (line 296, column 1): got ');
    Diagnostic_unsigned(t483);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t484);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t485 := g28;
  t486 := g27;
  if not (Less_unsigned(t485, t486)) then begin
    Diagnostic_text('kava: expect failed (line 297, column 1): got ');
    Diagnostic_unsigned(t485);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t486);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t487 := g27;
  t488 := g28;
  if not (Greater_unsigned(t487, t488)) then begin
    Diagnostic_text('kava: expect failed (line 298, column 1): got ');
    Diagnostic_unsigned(t487);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t488);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t489 := g28;
  t490 := g28;
  if not (Less_equal_unsigned(t489, t490)) then begin
    Diagnostic_text('kava: expect failed (line 299, column 1): got ');
    Diagnostic_unsigned(t489);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t490);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t491 := g27;
  t492 := g27;
  if not (Greater_equal_unsigned(t491, t492)) then begin
    Diagnostic_text('kava: expect failed (line 300, column 1): got ');
    Diagnostic_unsigned(t491);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t492);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t493 := g27;
  t494 := g27;
  if not (Less_equal_unsigned(t493, t494)) then begin
    Diagnostic_text('kava: expect failed (line 301, column 1): got ');
    Diagnostic_unsigned(t493);
    Diagnostic_text(', expected <= ');
    Diagnostic_unsigned(t494);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t495 := g28;
  t496 := g27;
  if not (Not_equal_integer(t495, t496)) then begin
    Diagnostic_text('kava: expect failed (line 302, column 1): got ');
    Diagnostic_unsigned(t495);
    Diagnostic_text(', expected != ');
    Diagnostic_unsigned(t496);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t497 := g24;
  t498 := g27;
  if not (Less_unsigned(t497, t498)) then begin
    Diagnostic_text('kava: expect failed (line 303, column 1): got ');
    Diagnostic_unsigned(t497);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t498);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t499 := g27;
  t500 := g24;
  if not (Greater_unsigned(t499, t500)) then begin
    Diagnostic_text('kava: expect failed (line 304, column 1): got ');
    Diagnostic_unsigned(t499);
    Diagnostic_text(', expected > ');
    Diagnostic_unsigned(t500);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t501 := g27;
  t502 := g24;
  if not (Greater_equal_unsigned(t501, t502)) then begin
    Diagnostic_text('kava: expect failed (line 305, column 1): got ');
    Diagnostic_unsigned(t501);
    Diagnostic_text(', expected >= ');
    Diagnostic_unsigned(t502);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t503 := g27;
  t504 := Int64($00000000000000FF);
  if not (Equal_integer(t503, t504)) then begin
    Diagnostic_text('kava: expect failed (line 306, column 1): got ');
    Diagnostic_unsigned(t503);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t504);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t505 := g24;
  t506 := g25;
  if Greater_unsigned(t505, t506) then begin
    t507 := g0;
    t508 := Int64($0000000000000001);
    t509 := Add_i64(t507, t508, 'kava: i64 overflow'#10, 1);
    g0 := t509;
  end else begin
  end;
  t510 := g24;
  t511 := g25;
  if Greater_equal_unsigned(t510, t511) then begin
    t512 := g0;
    t513 := Int64($0000000000000001);
    t514 := Add_i64(t512, t513, 'kava: i64 overflow'#10, 1);
    g0 := t514;
  end else begin
  end;
  t515 := g25;
  t516 := g24;
  if Less_unsigned(t515, t516) then begin
    t517 := g0;
    t518 := Int64($0000000000000001);
    t519 := Add_i64(t517, t518, 'kava: i64 overflow'#10, 1);
    g0 := t519;
  end else begin
  end;
  t520 := g25;
  t521 := g24;
  if Less_equal_unsigned(t520, t521) then begin
    t522 := g0;
    t523 := Int64($0000000000000001);
    t524 := Add_i64(t522, t523, 'kava: i64 overflow'#10, 1);
    g0 := t524;
  end else begin
  end;
  t525 := g24;
  t526 := g25;
  if Equal_integer(t525, t526) then begin
    t527 := g0;
    t528 := Int64($0000000000000001);
    t529 := Add_i64(t527, t528, 'kava: i64 overflow'#10, 1);
    g0 := t529;
  end else begin
  end;
  t530 := g24;
  t531 := g26;
  if Not_equal_integer(t530, t531) then begin
    t532 := g0;
    t533 := Int64($0000000000000001);
    t534 := Add_i64(t532, t533, 'kava: i64 overflow'#10, 1);
    g0 := t534;
  end else begin
  end;
  t535 := g24;
  t536 := g26;
  if Less_unsigned(t535, t536) then begin
    t537 := g0;
    t538 := Int64($0000000000000001);
    t539 := Add_i64(t537, t538, 'kava: i64 overflow'#10, 1);
    g0 := t539;
  end else begin
  end;
  t540 := g24;
  t541 := g26;
  if Greater_unsigned(t540, t541) then begin
    t542 := g0;
    t543 := Int64($0000000000000001);
    t544 := Add_i64(t542, t543, 'kava: i64 overflow'#10, 1);
    g0 := t544;
  end else begin
  end;
  t545 := g27;
  t546 := g28;
  if Less_unsigned(t545, t546) then begin
    t547 := g0;
    t548 := Int64($0000000000000001);
    t549 := Add_i64(t547, t548, 'kava: i64 overflow'#10, 1);
    g0 := t549;
  end else begin
  end;
  t550 := g28;
  t551 := g27;
  if Greater_unsigned(t550, t551) then begin
    t552 := g0;
    t553 := Int64($0000000000000001);
    t554 := Add_i64(t552, t553, 'kava: i64 overflow'#10, 1);
    g0 := t554;
  end else begin
  end;
  t555 := g27;
  t556 := g28;
  if Equal_integer(t555, t556) then begin
    t557 := g0;
    t558 := Int64($0000000000000001);
    t559 := Add_i64(t557, t558, 'kava: i64 overflow'#10, 1);
    g0 := t559;
  end else begin
  end;
  t560 := g27;
  t561 := g24;
  if Less_unsigned(t560, t561) then begin
    t562 := g0;
    t563 := Int64($0000000000000001);
    t564 := Add_i64(t562, t563, 'kava: i64 overflow'#10, 1);
    g0 := t564;
  end else begin
  end;
  t565 := g27;
  t566 := g24;
  if Less_equal_unsigned(t565, t566) then begin
    t567 := g0;
    t568 := Int64($0000000000000001);
    t569 := Add_i64(t567, t568, 'kava: i64 overflow'#10, 1);
    g0 := t569;
  end else begin
  end;
  t570 := g24;
  t571 := g25;
  if Less_unsigned(t570, t571) then begin
    t572 := g1;
    t573 := Int64($0000000000000001);
    t574 := Add_i64(t572, t573, 'kava: i64 overflow'#10, 1);
    g1 := t574;
  end else begin
    t575 := g0;
    t576 := Int64($0000000000000001);
    t577 := Add_i64(t575, t576, 'kava: i64 overflow'#10, 1);
    g0 := t577;
  end;
  t578 := Int64($0000000000000003);
  g29 := t578;
  t579 := Int64($0000000000000007);
  g30 := t579;
  t580 := Int64($0000000000000000);
  g31 := t580;
  t581 := g29;
  t582 := g30;
  if Less_signed(t581, t582) then begin
    t583 := g31;
    t584 := Int64($0000000000000001);
    t585 := Add_i64(t583, t584, 'kava: i64 overflow'#10, 1);
    g31 := t585;
  end else begin
  end;
  t586 := g30;
  t587 := g29;
  if Less_signed(t586, t587) then begin
    t588 := g0;
    t589 := Int64($0000000000000001);
    t590 := Add_i64(t588, t589, 'kava: i64 overflow'#10, 1);
    g0 := t590;
  end else begin
    t591 := g31;
    t592 := Int64($0000000000000001);
    t593 := Add_i64(t591, t592, 'kava: i64 overflow'#10, 1);
    g31 := t593;
  end;
  t594 := g29;
  t595 := g30;
  if Equal_integer(t594, t595) then begin
    t596 := g0;
    t597 := Int64($0000000000000001);
    t598 := Add_i64(t596, t597, 'kava: i64 overflow'#10, 1);
    g0 := t598;
  end else begin
    t599 := g29;
    t600 := g30;
    if Greater_signed(t599, t600) then begin
      t601 := g0;
      t602 := Int64($0000000000000001);
      t603 := Add_i64(t601, t602, 'kava: i64 overflow'#10, 1);
      g0 := t603;
    end else begin
      t604 := g29;
      t605 := g30;
      if Less_signed(t604, t605) then begin
        t606 := g31;
        t607 := Int64($0000000000000001);
        t608 := Add_i64(t606, t607, 'kava: i64 overflow'#10, 1);
        g31 := t608;
      end else begin
        t609 := g0;
        t610 := Int64($0000000000000001);
        t611 := Add_i64(t609, t610, 'kava: i64 overflow'#10, 1);
        g0 := t611;
      end;
    end;
  end;
  t612 := g29;
  t613 := g30;
  if Not_equal_integer(t612, t613) then begin
    t614 := g29;
    t615 := Int64($0000000000000002);
    if Greater_equal_signed(t614, t615) then begin
      t616 := g31;
      t617 := Int64($0000000000000001);
      t618 := Add_i64(t616, t617, 'kava: i64 overflow'#10, 1);
      g31 := t618;
    end else begin
    end;
  end else begin
  end;
  t619 := Int64($0000000000000002);
  t620 := g29;
  if Greater_signed(t619, t620) then begin
    t621 := g0;
    t622 := Int64($0000000000000001);
    t623 := Add_i64(t621, t622, 'kava: i64 overflow'#10, 1);
    g0 := t623;
  end else begin
  end;
  t624 := Int64($0000000000000002);
  t625 := g29;
  if Less_signed(t624, t625) then begin
    t626 := g31;
    t627 := Int64($0000000000000001);
    t628 := Add_i64(t626, t627, 'kava: i64 overflow'#10, 1);
    g31 := t628;
  end else begin
  end;
  t629 := g31;
  t630 := Int64($0000000000000005);
  if not (Equal_integer(t629, t630)) then begin
    Diagnostic_text('kava: expect failed (line 384, column 1): got ');
    Diagnostic_signed(t629);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t630);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t631 := Int64($0000000000000000);
  g32 := t631;
  t632 := Int64($0000000000000003);
  g33 := t632;
  t633 := Int64($0000000000000004);
  g34 := t633;
  t634 := Int64($0000000000000005);
  g35 := t634;
  while True do begin
    t635 := g32;
    t636 := g33;
    if not (Less_signed(t635, t636)) then Break;
    t637 := g32;
    t638 := Int64($0000000000000001);
    t639 := Add_i64(t637, t638, 'kava: i64 overflow'#10, 1);
    g32 := t639;
  end;
  t640 := g32;
  t641 := Int64($0000000000000003);
  if not (Equal_integer(t640, t641)) then begin
    Diagnostic_text('kava: expect failed (line 394, column 1): got ');
    Diagnostic_signed(t640);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t641);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  while True do begin
    t642 := g32;
    t643 := g35;
    if not (Less_equal_signed(t642, t643)) then Break;
    t644 := g32;
    t645 := Int64($0000000000000001);
    t646 := Add_i64(t644, t645, 'kava: i64 overflow'#10, 1);
    g32 := t646;
  end;
  t647 := g32;
  t648 := Int64($0000000000000006);
  if not (Equal_integer(t647, t648)) then begin
    Diagnostic_text('kava: expect failed (line 398, column 1): got ');
    Diagnostic_signed(t647);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t648);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  while True do begin
    t649 := g32;
    t650 := Int64($0000000000000002);
    if not (Greater_signed(t649, t650)) then Break;
    t651 := g32;
    t652 := Int64($0000000000000001);
    t653 := Subtract_i64(t651, t652, 'kava: i64 overflow'#10, 1);
    g32 := t653;
  end;
  t654 := g32;
  t655 := Int64($0000000000000002);
  if not (Equal_integer(t654, t655)) then begin
    Diagnostic_text('kava: expect failed (line 402, column 1): got ');
    Diagnostic_signed(t654);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t655);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  while True do begin
    t656 := g32;
    t657 := Int64($0000000000000001);
    if not (Greater_equal_signed(t656, t657)) then Break;
    t658 := g32;
    t659 := Int64($0000000000000001);
    t660 := Subtract_i64(t658, t659, 'kava: i64 overflow'#10, 1);
    g32 := t660;
  end;
  t661 := g32;
  t662 := Int64($0000000000000000);
  if not (Equal_integer(t661, t662)) then begin
    Diagnostic_text('kava: expect failed (line 406, column 1): got ');
    Diagnostic_signed(t661);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t662);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  while True do begin
    t663 := g32;
    t664 := g34;
    if not (Not_equal_integer(t663, t664)) then Break;
    t665 := g32;
    t666 := Int64($0000000000000001);
    t667 := Add_i64(t665, t666, 'kava: i64 overflow'#10, 1);
    g32 := t667;
  end;
  t668 := g32;
  t669 := Int64($0000000000000004);
  if not (Equal_integer(t668, t669)) then begin
    Diagnostic_text('kava: expect failed (line 410, column 1): got ');
    Diagnostic_signed(t668);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t669);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  while True do begin
    t670 := g32;
    t671 := g34;
    if not (Equal_integer(t670, t671)) then Break;
    t672 := g32;
    t673 := Int64($0000000000000001);
    t674 := Add_i64(t672, t673, 'kava: i64 overflow'#10, 1);
    g32 := t674;
  end;
  t675 := g32;
  t676 := Int64($0000000000000005);
  if not (Equal_integer(t675, t676)) then begin
    Diagnostic_text('kava: expect failed (line 414, column 1): got ');
    Diagnostic_signed(t675);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t676);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t677 := Int64($0000000000000000);
  g36 := t677;
  t678 := Int64($0000000000000003);
  g37 := t678;
  while True do begin
    t679 := g36;
    t680 := g37;
    if not (Less_unsigned(t679, t680)) then Break;
    t681 := g36;
    t682 := Int64($0000000000000001);
    t683 := Add_narrow(t681, t682, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    g36 := t683;
  end;
  t684 := g36;
  t685 := Int64($0000000000000003);
  if not (Equal_integer(t684, t685)) then begin
    Diagnostic_text('kava: expect failed (line 420, column 1): got ');
    Diagnostic_unsigned(t684);
    Diagnostic_text(', expected == ');
    Diagnostic_unsigned(t685);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t686 := Int64($0000000000000000);
  g38 := t686;
  t687 := Int64($000000000000000A);
  g39 := t687;
  t688 := Int64($0000000000000000);
  g40 := t688;
  while True do begin
    t689 := g38;
    t690 := g39;
    if not (Less_signed(t689, t690)) then Break;
    t691 := g38;
    t692 := Int64($0000000000000002);
    t693 := Remainder_signed(t691, t692, 'kava: division by zero'#10, 1);
    t694 := Int64($0000000000000000);
    if Equal_integer(t693, t694) then begin
      t695 := g40;
      t696 := Int64($0000000000000001);
      t697 := Add_i64(t695, t696, 'kava: i64 overflow'#10, 1);
      g40 := t697;
    end else begin
    end;
    t698 := g38;
    t699 := Int64($0000000000000001);
    t700 := Add_i64(t698, t699, 'kava: i64 overflow'#10, 1);
    g38 := t700;
  end;
  t701 := g40;
  t702 := Int64($0000000000000005);
  if not (Equal_integer(t701, t702)) then begin
    Diagnostic_text('kava: expect failed (line 430, column 1): got ');
    Diagnostic_signed(t701);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t702);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t703 := Int64($0000000000000007);
  t704 := f0(t703);
  t705 := Int64($0000000000000002);
  if not (Equal_integer(t704, t705)) then begin
    Diagnostic_text('kava: expect failed (line 451, column 1): got ');
    Diagnostic_signed(t704);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t705);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t706 := Int64($0000000000000001);
  t707 := f0(t706);
  t708 := Int64($0000000000000001);
  if not (Equal_integer(t707, t708)) then begin
    Diagnostic_text('kava: expect failed (line 452, column 1): got ');
    Diagnostic_signed(t707);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t708);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t709 := Int64($0000000000000000);
  t710 := f1(t709);
  t711 := Int64($0000000000000001);
  if not (Equal_integer(t710, t711)) then begin
    Diagnostic_text('kava: expect failed (line 453, column 1): got ');
    Diagnostic_signed(t710);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t711);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t712 := Int64($0000000000000005);
  t713 := f1(t712);
  t714 := Int64($0000000000000005);
  if not (Equal_integer(t713, t714)) then begin
    Diagnostic_text('kava: expect failed (line 454, column 1): got ');
    Diagnostic_signed(t713);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t714);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t715 := Int64($0000000000000001);
  t716 := f2(t715);
  t717 := Int64($0000000000000001);
  if not (Equal_integer(t716, t717)) then begin
    Diagnostic_text('kava: expect failed (line 455, column 1): got ');
    Diagnostic_signed(t716);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t717);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t718 := Int64($0000000000000002);
  t719 := f2(t718);
  t720 := Int64($0000000000000000);
  if not (Equal_integer(t719, t720)) then begin
    Diagnostic_text('kava: expect failed (line 456, column 1): got ');
    Diagnostic_signed(t719);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t720);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t721 := Int64($0000000000000009);
  t722 := f3(t721);
  t723 := Int64($0000000000000002);
  if not (Equal_integer(t722, t723)) then begin
    Diagnostic_text('kava: expect failed (line 457, column 1): got ');
    Diagnostic_signed(t722);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t723);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t724 := Int64($0000000000000000);
  t725 := f3(t724);
  t726 := Int64($0000000000000000);
  if not (Equal_integer(t725, t726)) then begin
    Diagnostic_text('kava: expect failed (line 458, column 1): got ');
    Diagnostic_signed(t725);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t726);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t727 := Int64($0000000000000000);
  t728 := f4(t727);
  t729 := Int64($0000000000000001);
  if not (Equal_integer(t728, t729)) then begin
    Diagnostic_text('kava: expect failed (line 459, column 1): got ');
    Diagnostic_signed(t728);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t729);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t730 := Int64($0000000000000005);
  t731 := f4(t730);
  t732 := Int64($0000000000000000);
  if not (Equal_integer(t731, t732)) then begin
    Diagnostic_text('kava: expect failed (line 460, column 1): got ');
    Diagnostic_signed(t731);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t732);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t733 := Int64($0000000000000002);
  t734 := f5(t733);
  t735 := Int64($0000000000000000);
  if not (Equal_integer(t734, t735)) then begin
    Diagnostic_text('kava: expect failed (line 461, column 1): got ');
    Diagnostic_signed(t734);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t735);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t736 := Int64($0000000000000003);
  t737 := f5(t736);
  t738 := Int64($0000000000000001);
  if not (Equal_integer(t737, t738)) then begin
    Diagnostic_text('kava: expect failed (line 462, column 1): got ');
    Diagnostic_signed(t737);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t738);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t739 := g0;
  t740 := Int64($0000000000000000);
  if not (Equal_integer(t739, t740)) then begin
    Diagnostic_text('kava: expect failed (line 464, column 1): got ');
    Diagnostic_signed(t739);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t740);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t741 := g1;
  t742 := Int64($0000000000000005);
  if not (Equal_integer(t741, t742)) then begin
    Diagnostic_text('kava: expect failed (line 465, column 1): got ');
    Diagnostic_signed(t741);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t742);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
