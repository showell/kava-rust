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
function f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64): Int64; forward;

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
  t743: Int64;
  t744: Int64;
  t745: Int64;
  t746: Int64;
  t747: Int64;
  t748: Int64;
  t749: Int64;
  t750: Int64;
  t751: Int64;
  t752: Int64;
  t753: Int64;
  t754: Int64;
  t755: Int64;
  t756: Int64;
  t757: Int64;
  t758: Int64;
  t759: Int64;
  t760: Int64;
  t761: Int64;
  t762: Int64;
  t763: Int64;
  t764: Int64;
  t765: Int64;
  t766: Int64;
  t767: Int64;
  t768: Int64;
  t769: Int64;
  t770: Int64;
  t771: Int64;
  t772: Int64;
  t773: Int64;
  t774: Int64;
  t775: Int64;
  t776: Int64;
  t777: Int64;
  t778: Int64;
  t779: Int64;
  t780: Int64;
  t781: Int64;
  t782: Int64;
  t783: Int64;
  t784: Int64;
  t785: Int64;
  t786: Int64;
  t787: Int64;
  t788: Int64;
  t789: Int64;
  t790: Int64;
  t791: Int64;
  t792: Int64;
  t793: Int64;
  t794: Int64;
  t795: Int64;
  t796: Int64;
  t797: Int64;
  t798: Int64;
  t799: Int64;
  t800: Int64;
  t801: Int64;
  t802: Int64;
  t803: Int64;
  t804: Int64;
  t805: Int64;
  t806: Int64;
  t807: Int64;
  t808: Int64;
  t809: Int64;
  t810: Int64;
  t811: Int64;
  t812: Int64;
  t813: Int64;
  t814: Int64;
  t815: Int64;
  t816: Int64;
  t817: Int64;
  t818: Int64;
  t819: Int64;
  t820: Int64;
  t821: Int64;
  t822: Int64;
  t823: Int64;
  t824: Int64;
  t825: Int64;
  t826: Int64;
  t827: Int64;
  t828: Int64;
  t829: Int64;
  t830: Int64;
  t831: Int64;
  t832: Int64;
  t833: Int64;
  t834: Int64;
  t835: Int64;
  t836: Int64;
  t837: Int64;
  t838: Int64;
  t839: Int64;
  t840: Int64;
  t841: Int64;
  t842: Int64;
  t843: Int64;
  t844: Int64;
  t845: Int64;
  t846: Int64;
  t847: Int64;
  t848: Int64;
  t849: Int64;
  t850: Int64;
  t851: Int64;
  t852: Int64;
  t853: Int64;
  t854: Int64;
  t855: Int64;
  t856: Int64;
  t857: Int64;
  t858: Int64;
  t859: Int64;
  t860: Int64;
  t861: Int64;
  t862: Int64;
  t863: Int64;
  t864: Int64;
  t865: Int64;
  t866: Int64;
  t867: Int64;
  t868: Int64;
  t869: Int64;
  t870: Int64;
  t871: Int64;
  t872: Int64;
  t873: Int64;
  t874: Int64;
  t875: Int64;
  t876: Int64;
  t877: Int64;
  t878: Int64;
  t879: Int64;
  t880: Int64;
  t881: Int64;
  t882: Int64;
  t883: Int64;
  t884: Int64;
  t885: Int64;
  t886: Int64;
  t887: Int64;
  t888: Int64;
  t889: Int64;
  t890: Int64;
  t891: Int64;
  t892: Int64;
  t893: Int64;
  t894: Int64;
  t895: Int64;
  t896: Int64;
  t897: Int64;
  t898: Int64;
  t899: Int64;
  t900: Int64;
  t901: Int64;
  t902: Int64;
  t903: Int64;
  t904: Int64;
  t905: Int64;
  t906: Int64;
  t907: Int64;
  t908: Int64;
  t909: Int64;
  t910: Int64;
  t911: Int64;
  t912: Int64;
  t913: Int64;
  t914: Int64;
  t915: Int64;
  t916: Int64;
  t917: Int64;
  t918: Int64;
  t919: Int64;
  t920: Int64;
  t921: Int64;
  t922: Int64;
  t923: Int64;
  t924: Int64;
  t925: Int64;
  t926: Int64;
  t927: Int64;
  t928: Int64;
  t929: Int64;
  t930: Int64;
  t931: Int64;
  t932: Int64;
  t933: Int64;
  t934: Int64;
  t935: Int64;
  t936: Int64;
  t937: Int64;
  t938: Int64;
  t939: Int64;
  t940: Int64;
  t941: Int64;
  t942: Int64;
  t943: Int64;
  t944: Int64;
  t945: Int64;
  t946: Int64;
  t947: Int64;
  t948: Int64;
  t949: Int64;
  t950: Int64;
  t951: Int64;
  t952: Int64;
  t953: Int64;
  t954: Int64;
  t955: Int64;
  t956: Int64;
  t957: Int64;
  t958: Int64;
  t959: Int64;
  t960: Int64;
  t961: Int64;
  t962: Int64;
  t963: Int64;
  t964: Int64;
  t965: Int64;
  t966: Int64;
  t967: Int64;
  t968: Int64;
  t969: Int64;
  t970: Int64;
  t971: Int64;
  t972: Int64;
  t973: Int64;
  t974: Int64;
  t975: Int64;
  t976: Int64;
  t977: Int64;
  t978: Int64;
  t979: Int64;
  t980: Int64;
  t981: Int64;
  t982: Int64;
  t983: Int64;
  t984: Int64;
  t985: Int64;
  t986: Int64;
  t987: Int64;
  t988: Int64;
  t989: Int64;
  t990: Int64;
  t991: Int64;
  t992: Int64;
  t993: Int64;
  t994: Int64;
  t995: Int64;
  t996: Int64;
  t997: Int64;
  t998: Int64;
  t999: Int64;
  t1000: Int64;
  t1001: Int64;
  t1002: Int64;
  t1003: Int64;
  t1004: Int64;
  t1005: Int64;
  t1006: Int64;
  t1007: Int64;
  t1008: Int64;
  t1009: Int64;
  t1010: Int64;
  t1011: Int64;
  t1012: Int64;
  t1013: Int64;
  t1014: Int64;
  t1015: Int64;
  t1016: Int64;
  t1017: Int64;
  t1018: Int64;
  t1019: Int64;
  t1020: Int64;
  t1021: Int64;
  t1022: Int64;
  t1023: Int64;
  t1024: Int64;
  t1025: Int64;
  t1026: Int64;
  t1027: Int64;
  t1028: Int64;
  t1029: Int64;
  t1030: Int64;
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
    t518 := Int64($0000000000000080);
    if Equal_integer(t0, t518) then begin
      if Equal_integer(t1, t3) then begin
        t519 := Int64($0000000000000001);
        t521 := t519;
      end else begin
        t520 := Int64($0000000000000000);
        t521 := t520;
      end;
      l4 := t521;
    end else begin
    end;
    t522 := Int64($0000000000000081);
    if Equal_integer(t0, t522) then begin
      if Equal_integer(t1, t3) then begin
        t523 := Int64($0000000000000001);
        t525 := t523;
      end else begin
        t524 := Int64($0000000000000000);
        t525 := t524;
      end;
      l4 := t525;
    end else begin
    end;
    t526 := Int64($0000000000000082);
    if Equal_integer(t0, t526) then begin
      if Equal_integer(t1, t3) then begin
        t527 := Int64($0000000000000001);
        t529 := t527;
      end else begin
        t528 := Int64($0000000000000000);
        t529 := t528;
      end;
      l4 := t529;
    end else begin
    end;
    t530 := Int64($0000000000000083);
    if Equal_integer(t0, t530) then begin
      if Equal_integer(t1, t3) then begin
        t531 := Int64($0000000000000001);
        t533 := t531;
      end else begin
        t532 := Int64($0000000000000000);
        t533 := t532;
      end;
      l4 := t533;
    end else begin
    end;
    t534 := Int64($0000000000000084);
    if Equal_integer(t0, t534) then begin
      if Equal_integer(t1, t3) then begin
        t535 := Int64($0000000000000001);
        t537 := t535;
      end else begin
        t536 := Int64($0000000000000000);
        t537 := t536;
      end;
      l4 := t537;
    end else begin
    end;
    t538 := Int64($0000000000000085);
    if Equal_integer(t0, t538) then begin
      if Equal_integer(t1, t3) then begin
        t539 := Int64($0000000000000001);
        t541 := t539;
      end else begin
        t540 := Int64($0000000000000000);
        t541 := t540;
      end;
      l4 := t541;
    end else begin
    end;
    t542 := Int64($0000000000000086);
    if Equal_integer(t0, t542) then begin
      if Equal_integer(t1, t3) then begin
        t543 := Int64($0000000000000001);
        t545 := t543;
      end else begin
        t544 := Int64($0000000000000000);
        t545 := t544;
      end;
      l4 := t545;
    end else begin
    end;
    t546 := Int64($0000000000000087);
    if Equal_integer(t0, t546) then begin
      if Equal_integer(t1, t3) then begin
        t547 := Int64($0000000000000001);
        t549 := t547;
      end else begin
        t548 := Int64($0000000000000000);
        t549 := t548;
      end;
      l4 := t549;
    end else begin
    end;
    t550 := Int64($0000000000000088);
    if Equal_integer(t0, t550) then begin
      if Equal_integer(t1, t3) then begin
        t551 := Int64($0000000000000001);
        t553 := t551;
      end else begin
        t552 := Int64($0000000000000000);
        t553 := t552;
      end;
      l4 := t553;
    end else begin
    end;
    t554 := Int64($0000000000000089);
    if Equal_integer(t0, t554) then begin
      if Equal_integer(t1, t3) then begin
        t555 := Int64($0000000000000001);
        t557 := t555;
      end else begin
        t556 := Int64($0000000000000000);
        t557 := t556;
      end;
      l4 := t557;
    end else begin
    end;
    t558 := Int64($000000000000008A);
    if Equal_integer(t0, t558) then begin
      if Equal_integer(t1, t3) then begin
        t559 := Int64($0000000000000001);
        t561 := t559;
      end else begin
        t560 := Int64($0000000000000000);
        t561 := t560;
      end;
      l4 := t561;
    end else begin
    end;
    t562 := Int64($000000000000008B);
    if Equal_integer(t0, t562) then begin
      if Equal_integer(t1, t3) then begin
        t563 := Int64($0000000000000001);
        t565 := t563;
      end else begin
        t564 := Int64($0000000000000000);
        t565 := t564;
      end;
      l4 := t565;
    end else begin
    end;
    t566 := Int64($000000000000008C);
    if Equal_integer(t0, t566) then begin
      if Equal_integer(t1, t3) then begin
        t567 := Int64($0000000000000001);
        t569 := t567;
      end else begin
        t568 := Int64($0000000000000000);
        t569 := t568;
      end;
      l4 := t569;
    end else begin
    end;
    t570 := Int64($000000000000008D);
    if Equal_integer(t0, t570) then begin
      if Equal_integer(t1, t3) then begin
        t571 := Int64($0000000000000001);
        t573 := t571;
      end else begin
        t572 := Int64($0000000000000000);
        t573 := t572;
      end;
      l4 := t573;
    end else begin
    end;
    t574 := Int64($000000000000008E);
    if Equal_integer(t0, t574) then begin
      if Equal_integer(t1, t3) then begin
        t575 := Int64($0000000000000001);
        t577 := t575;
      end else begin
        t576 := Int64($0000000000000000);
        t577 := t576;
      end;
      l4 := t577;
    end else begin
    end;
    t578 := Int64($000000000000008F);
    if Equal_integer(t0, t578) then begin
      if Equal_integer(t1, t3) then begin
        t579 := Int64($0000000000000001);
        t581 := t579;
      end else begin
        t580 := Int64($0000000000000000);
        t581 := t580;
      end;
      l4 := t581;
    end else begin
    end;
    t582 := Int64($0000000000000090);
    if Equal_integer(t0, t582) then begin
      if Equal_integer(t1, t3) then begin
        t583 := Int64($0000000000000001);
        t585 := t583;
      end else begin
        t584 := Int64($0000000000000000);
        t585 := t584;
      end;
      l4 := t585;
    end else begin
    end;
    t586 := Int64($0000000000000091);
    if Equal_integer(t0, t586) then begin
      if Equal_integer(t1, t3) then begin
        t587 := Int64($0000000000000001);
        t589 := t587;
      end else begin
        t588 := Int64($0000000000000000);
        t589 := t588;
      end;
      l4 := t589;
    end else begin
    end;
    t590 := Int64($0000000000000092);
    if Equal_integer(t0, t590) then begin
      if Equal_integer(t1, t3) then begin
        t591 := Int64($0000000000000001);
        t593 := t591;
      end else begin
        t592 := Int64($0000000000000000);
        t593 := t592;
      end;
      l4 := t593;
    end else begin
    end;
    t594 := Int64($0000000000000093);
    if Equal_integer(t0, t594) then begin
      if Equal_integer(t1, t3) then begin
        t595 := Int64($0000000000000001);
        t597 := t595;
      end else begin
        t596 := Int64($0000000000000000);
        t597 := t596;
      end;
      l4 := t597;
    end else begin
    end;
    t598 := Int64($0000000000000094);
    if Equal_integer(t0, t598) then begin
      if Equal_integer(t1, t3) then begin
        t599 := Int64($0000000000000001);
        t601 := t599;
      end else begin
        t600 := Int64($0000000000000000);
        t601 := t600;
      end;
      l4 := t601;
    end else begin
    end;
    t602 := Int64($0000000000000095);
    if Equal_integer(t0, t602) then begin
      if Equal_integer(t1, t3) then begin
        t603 := Int64($0000000000000001);
        t605 := t603;
      end else begin
        t604 := Int64($0000000000000000);
        t605 := t604;
      end;
      l4 := t605;
    end else begin
    end;
    t606 := Int64($0000000000000096);
    if Equal_integer(t0, t606) then begin
      if Equal_integer(t1, t3) then begin
        t607 := Int64($0000000000000001);
        t609 := t607;
      end else begin
        t608 := Int64($0000000000000000);
        t609 := t608;
      end;
      l4 := t609;
    end else begin
    end;
    t610 := Int64($0000000000000097);
    if Equal_integer(t0, t610) then begin
      if Equal_integer(t1, t3) then begin
        t611 := Int64($0000000000000001);
        t613 := t611;
      end else begin
        t612 := Int64($0000000000000000);
        t613 := t612;
      end;
      l4 := t613;
    end else begin
    end;
    t614 := Int64($0000000000000098);
    if Equal_integer(t0, t614) then begin
      if Equal_integer(t1, t3) then begin
        t615 := Int64($0000000000000001);
        t617 := t615;
      end else begin
        t616 := Int64($0000000000000000);
        t617 := t616;
      end;
      l4 := t617;
    end else begin
    end;
    t618 := Int64($0000000000000099);
    if Equal_integer(t0, t618) then begin
      if Equal_integer(t1, t3) then begin
        t619 := Int64($0000000000000001);
        t621 := t619;
      end else begin
        t620 := Int64($0000000000000000);
        t621 := t620;
      end;
      l4 := t621;
    end else begin
    end;
    t622 := Int64($000000000000009A);
    if Equal_integer(t0, t622) then begin
      if Equal_integer(t1, t3) then begin
        t623 := Int64($0000000000000001);
        t625 := t623;
      end else begin
        t624 := Int64($0000000000000000);
        t625 := t624;
      end;
      l4 := t625;
    end else begin
    end;
    t626 := Int64($000000000000009B);
    if Equal_integer(t0, t626) then begin
      if Equal_integer(t1, t3) then begin
        t627 := Int64($0000000000000001);
        t629 := t627;
      end else begin
        t628 := Int64($0000000000000000);
        t629 := t628;
      end;
      l4 := t629;
    end else begin
    end;
    t630 := Int64($000000000000009C);
    if Equal_integer(t0, t630) then begin
      if Equal_integer(t1, t3) then begin
        t631 := Int64($0000000000000001);
        t633 := t631;
      end else begin
        t632 := Int64($0000000000000000);
        t633 := t632;
      end;
      l4 := t633;
    end else begin
    end;
    t634 := Int64($000000000000009D);
    if Equal_integer(t0, t634) then begin
      if Equal_integer(t1, t3) then begin
        t635 := Int64($0000000000000001);
        t637 := t635;
      end else begin
        t636 := Int64($0000000000000000);
        t637 := t636;
      end;
      l4 := t637;
    end else begin
    end;
    t638 := Int64($000000000000009E);
    if Equal_integer(t0, t638) then begin
      if Equal_integer(t1, t3) then begin
        t639 := Int64($0000000000000001);
        t641 := t639;
      end else begin
        t640 := Int64($0000000000000000);
        t641 := t640;
      end;
      l4 := t641;
    end else begin
    end;
    t642 := Int64($000000000000009F);
    if Equal_integer(t0, t642) then begin
      if Equal_integer(t1, t3) then begin
        t643 := Int64($0000000000000001);
        t645 := t643;
      end else begin
        t644 := Int64($0000000000000000);
        t645 := t644;
      end;
      l4 := t645;
    end else begin
    end;
    t646 := Int64($00000000000000A0);
    if Equal_integer(t0, t646) then begin
      if Equal_integer(t1, t3) then begin
        t647 := Int64($0000000000000001);
        t649 := t647;
      end else begin
        t648 := Int64($0000000000000000);
        t649 := t648;
      end;
      l4 := t649;
    end else begin
    end;
    t650 := Int64($00000000000000A1);
    if Equal_integer(t0, t650) then begin
      if Equal_integer(t1, t3) then begin
        t651 := Int64($0000000000000001);
        t653 := t651;
      end else begin
        t652 := Int64($0000000000000000);
        t653 := t652;
      end;
      l4 := t653;
    end else begin
    end;
    t654 := Int64($00000000000000A2);
    if Equal_integer(t0, t654) then begin
      if Equal_integer(t1, t3) then begin
        t655 := Int64($0000000000000001);
        t657 := t655;
      end else begin
        t656 := Int64($0000000000000000);
        t657 := t656;
      end;
      l4 := t657;
    end else begin
    end;
    t658 := Int64($00000000000000A3);
    if Equal_integer(t0, t658) then begin
      if Equal_integer(t1, t3) then begin
        t659 := Int64($0000000000000001);
        t661 := t659;
      end else begin
        t660 := Int64($0000000000000000);
        t661 := t660;
      end;
      l4 := t661;
    end else begin
    end;
    t662 := Int64($00000000000000A4);
    if Equal_integer(t0, t662) then begin
      if Equal_integer(t1, t3) then begin
        t663 := Int64($0000000000000001);
        t665 := t663;
      end else begin
        t664 := Int64($0000000000000000);
        t665 := t664;
      end;
      l4 := t665;
    end else begin
    end;
    t666 := Int64($00000000000000A5);
    if Equal_integer(t0, t666) then begin
      if Equal_integer(t1, t3) then begin
        t667 := Int64($0000000000000001);
        t669 := t667;
      end else begin
        t668 := Int64($0000000000000000);
        t669 := t668;
      end;
      l4 := t669;
    end else begin
    end;
    t670 := Int64($00000000000000A6);
    if Equal_integer(t0, t670) then begin
      if Equal_integer(t1, t3) then begin
        t671 := Int64($0000000000000001);
        t673 := t671;
      end else begin
        t672 := Int64($0000000000000000);
        t673 := t672;
      end;
      l4 := t673;
    end else begin
    end;
    t674 := Int64($00000000000000A7);
    if Equal_integer(t0, t674) then begin
      if Equal_integer(t1, t3) then begin
        t675 := Int64($0000000000000001);
        t677 := t675;
      end else begin
        t676 := Int64($0000000000000000);
        t677 := t676;
      end;
      l4 := t677;
    end else begin
    end;
    t678 := Int64($00000000000000A8);
    if Equal_integer(t0, t678) then begin
      if Equal_integer(t1, t3) then begin
        t679 := Int64($0000000000000001);
        t681 := t679;
      end else begin
        t680 := Int64($0000000000000000);
        t681 := t680;
      end;
      l4 := t681;
    end else begin
    end;
    t682 := Int64($00000000000000A9);
    if Equal_integer(t0, t682) then begin
      if Equal_integer(t1, t3) then begin
        t683 := Int64($0000000000000001);
        t685 := t683;
      end else begin
        t684 := Int64($0000000000000000);
        t685 := t684;
      end;
      l4 := t685;
    end else begin
    end;
    t686 := Int64($00000000000000AA);
    if Equal_integer(t0, t686) then begin
      if Equal_integer(t1, t3) then begin
        t687 := Int64($0000000000000001);
        t689 := t687;
      end else begin
        t688 := Int64($0000000000000000);
        t689 := t688;
      end;
      l4 := t689;
    end else begin
    end;
    t690 := Int64($00000000000000AB);
    if Equal_integer(t0, t690) then begin
      if Equal_integer(t1, t3) then begin
        t691 := Int64($0000000000000001);
        t693 := t691;
      end else begin
        t692 := Int64($0000000000000000);
        t693 := t692;
      end;
      l4 := t693;
    end else begin
    end;
    t694 := Int64($00000000000000AC);
    if Equal_integer(t0, t694) then begin
      if Equal_integer(t1, t3) then begin
        t695 := Int64($0000000000000001);
        t697 := t695;
      end else begin
        t696 := Int64($0000000000000000);
        t697 := t696;
      end;
      l4 := t697;
    end else begin
    end;
    t698 := Int64($00000000000000AD);
    if Equal_integer(t0, t698) then begin
      if Equal_integer(t1, t3) then begin
        t699 := Int64($0000000000000001);
        t701 := t699;
      end else begin
        t700 := Int64($0000000000000000);
        t701 := t700;
      end;
      l4 := t701;
    end else begin
    end;
    t702 := Int64($00000000000000AE);
    if Equal_integer(t0, t702) then begin
      if Equal_integer(t1, t3) then begin
        t703 := Int64($0000000000000001);
        t705 := t703;
      end else begin
        t704 := Int64($0000000000000000);
        t705 := t704;
      end;
      l4 := t705;
    end else begin
    end;
    t706 := Int64($00000000000000AF);
    if Equal_integer(t0, t706) then begin
      if Equal_integer(t1, t3) then begin
        t707 := Int64($0000000000000001);
        t709 := t707;
      end else begin
        t708 := Int64($0000000000000000);
        t709 := t708;
      end;
      l4 := t709;
    end else begin
    end;
    t710 := Int64($00000000000000B0);
    if Equal_integer(t0, t710) then begin
      if Equal_integer(t1, t3) then begin
        t711 := Int64($0000000000000001);
        t713 := t711;
      end else begin
        t712 := Int64($0000000000000000);
        t713 := t712;
      end;
      l4 := t713;
    end else begin
    end;
    t714 := Int64($00000000000000B1);
    if Equal_integer(t0, t714) then begin
      if Equal_integer(t1, t3) then begin
        t715 := Int64($0000000000000001);
        t717 := t715;
      end else begin
        t716 := Int64($0000000000000000);
        t717 := t716;
      end;
      l4 := t717;
    end else begin
    end;
    t718 := Int64($00000000000000B2);
    if Equal_integer(t0, t718) then begin
      if Equal_integer(t1, t3) then begin
        t719 := Int64($0000000000000001);
        t721 := t719;
      end else begin
        t720 := Int64($0000000000000000);
        t721 := t720;
      end;
      l4 := t721;
    end else begin
    end;
    t722 := Int64($00000000000000B3);
    if Equal_integer(t0, t722) then begin
      if Equal_integer(t1, t3) then begin
        t723 := Int64($0000000000000001);
        t725 := t723;
      end else begin
        t724 := Int64($0000000000000000);
        t725 := t724;
      end;
      l4 := t725;
    end else begin
    end;
    t726 := Int64($00000000000000B4);
    if Equal_integer(t0, t726) then begin
      if Equal_integer(t1, t3) then begin
        t727 := Int64($0000000000000001);
        t729 := t727;
      end else begin
        t728 := Int64($0000000000000000);
        t729 := t728;
      end;
      l4 := t729;
    end else begin
    end;
    t730 := Int64($00000000000000B5);
    if Equal_integer(t0, t730) then begin
      if Equal_integer(t1, t3) then begin
        t731 := Int64($0000000000000001);
        t733 := t731;
      end else begin
        t732 := Int64($0000000000000000);
        t733 := t732;
      end;
      l4 := t733;
    end else begin
    end;
    t734 := Int64($00000000000000B6);
    if Equal_integer(t0, t734) then begin
      if Equal_integer(t1, t3) then begin
        t735 := Int64($0000000000000001);
        t737 := t735;
      end else begin
        t736 := Int64($0000000000000000);
        t737 := t736;
      end;
      l4 := t737;
    end else begin
    end;
    t738 := Int64($00000000000000B7);
    if Equal_integer(t0, t738) then begin
      if Equal_integer(t1, t3) then begin
        t739 := Int64($0000000000000001);
        t741 := t739;
      end else begin
        t740 := Int64($0000000000000000);
        t741 := t740;
      end;
      l4 := t741;
    end else begin
    end;
    t742 := Int64($00000000000000B8);
    if Equal_integer(t0, t742) then begin
      if Equal_integer(t1, t3) then begin
        t743 := Int64($0000000000000001);
        t745 := t743;
      end else begin
        t744 := Int64($0000000000000000);
        t745 := t744;
      end;
      l4 := t745;
    end else begin
    end;
    t746 := Int64($00000000000000B9);
    if Equal_integer(t0, t746) then begin
      if Equal_integer(t1, t3) then begin
        t747 := Int64($0000000000000001);
        t749 := t747;
      end else begin
        t748 := Int64($0000000000000000);
        t749 := t748;
      end;
      l4 := t749;
    end else begin
    end;
    t750 := Int64($00000000000000BA);
    if Equal_integer(t0, t750) then begin
      if Equal_integer(t1, t3) then begin
        t751 := Int64($0000000000000001);
        t753 := t751;
      end else begin
        t752 := Int64($0000000000000000);
        t753 := t752;
      end;
      l4 := t753;
    end else begin
    end;
    t754 := Int64($00000000000000BB);
    if Equal_integer(t0, t754) then begin
      if Equal_integer(t1, t3) then begin
        t755 := Int64($0000000000000001);
        t757 := t755;
      end else begin
        t756 := Int64($0000000000000000);
        t757 := t756;
      end;
      l4 := t757;
    end else begin
    end;
    t758 := Int64($00000000000000BC);
    if Equal_integer(t0, t758) then begin
      if Equal_integer(t1, t3) then begin
        t759 := Int64($0000000000000001);
        t761 := t759;
      end else begin
        t760 := Int64($0000000000000000);
        t761 := t760;
      end;
      l4 := t761;
    end else begin
    end;
    t762 := Int64($00000000000000BD);
    if Equal_integer(t0, t762) then begin
      if Equal_integer(t1, t3) then begin
        t763 := Int64($0000000000000001);
        t765 := t763;
      end else begin
        t764 := Int64($0000000000000000);
        t765 := t764;
      end;
      l4 := t765;
    end else begin
    end;
    t766 := Int64($00000000000000BE);
    if Equal_integer(t0, t766) then begin
      if Equal_integer(t1, t3) then begin
        t767 := Int64($0000000000000001);
        t769 := t767;
      end else begin
        t768 := Int64($0000000000000000);
        t769 := t768;
      end;
      l4 := t769;
    end else begin
    end;
    t770 := Int64($00000000000000BF);
    if Equal_integer(t0, t770) then begin
      if Equal_integer(t1, t3) then begin
        t771 := Int64($0000000000000001);
        t773 := t771;
      end else begin
        t772 := Int64($0000000000000000);
        t773 := t772;
      end;
      l4 := t773;
    end else begin
    end;
    t774 := Int64($00000000000000C0);
    if Equal_integer(t0, t774) then begin
      if Equal_integer(t1, t3) then begin
        t775 := Int64($0000000000000001);
        t777 := t775;
      end else begin
        t776 := Int64($0000000000000000);
        t777 := t776;
      end;
      l4 := t777;
    end else begin
    end;
    t778 := Int64($00000000000000C1);
    if Equal_integer(t0, t778) then begin
      if Equal_integer(t1, t3) then begin
        t779 := Int64($0000000000000001);
        t781 := t779;
      end else begin
        t780 := Int64($0000000000000000);
        t781 := t780;
      end;
      l4 := t781;
    end else begin
    end;
    t782 := Int64($00000000000000C2);
    if Equal_integer(t0, t782) then begin
      if Equal_integer(t1, t3) then begin
        t783 := Int64($0000000000000001);
        t785 := t783;
      end else begin
        t784 := Int64($0000000000000000);
        t785 := t784;
      end;
      l4 := t785;
    end else begin
    end;
    t786 := Int64($00000000000000C3);
    if Equal_integer(t0, t786) then begin
      if Equal_integer(t1, t3) then begin
        t787 := Int64($0000000000000001);
        t789 := t787;
      end else begin
        t788 := Int64($0000000000000000);
        t789 := t788;
      end;
      l4 := t789;
    end else begin
    end;
    t790 := Int64($00000000000000C4);
    if Equal_integer(t0, t790) then begin
      if Equal_integer(t1, t3) then begin
        t791 := Int64($0000000000000001);
        t793 := t791;
      end else begin
        t792 := Int64($0000000000000000);
        t793 := t792;
      end;
      l4 := t793;
    end else begin
    end;
    t794 := Int64($00000000000000C5);
    if Equal_integer(t0, t794) then begin
      if Equal_integer(t1, t3) then begin
        t795 := Int64($0000000000000001);
        t797 := t795;
      end else begin
        t796 := Int64($0000000000000000);
        t797 := t796;
      end;
      l4 := t797;
    end else begin
    end;
    t798 := Int64($00000000000000C6);
    if Equal_integer(t0, t798) then begin
      if Equal_integer(t1, t3) then begin
        t799 := Int64($0000000000000001);
        t801 := t799;
      end else begin
        t800 := Int64($0000000000000000);
        t801 := t800;
      end;
      l4 := t801;
    end else begin
    end;
    t802 := Int64($00000000000000C7);
    if Equal_integer(t0, t802) then begin
      if Equal_integer(t1, t3) then begin
        t803 := Int64($0000000000000001);
        t805 := t803;
      end else begin
        t804 := Int64($0000000000000000);
        t805 := t804;
      end;
      l4 := t805;
    end else begin
    end;
    t806 := Int64($00000000000000C8);
    if Equal_integer(t0, t806) then begin
      if Equal_integer(t1, t3) then begin
        t807 := Int64($0000000000000001);
        t809 := t807;
      end else begin
        t808 := Int64($0000000000000000);
        t809 := t808;
      end;
      l4 := t809;
    end else begin
    end;
    t810 := Int64($00000000000000C9);
    if Equal_integer(t0, t810) then begin
      if Equal_integer(t1, t3) then begin
        t811 := Int64($0000000000000001);
        t813 := t811;
      end else begin
        t812 := Int64($0000000000000000);
        t813 := t812;
      end;
      l4 := t813;
    end else begin
    end;
    t814 := Int64($00000000000000CA);
    if Equal_integer(t0, t814) then begin
      if Equal_integer(t1, t3) then begin
        t815 := Int64($0000000000000001);
        t817 := t815;
      end else begin
        t816 := Int64($0000000000000000);
        t817 := t816;
      end;
      l4 := t817;
    end else begin
    end;
    t818 := Int64($00000000000000CB);
    if Equal_integer(t0, t818) then begin
      if Equal_integer(t1, t3) then begin
        t819 := Int64($0000000000000001);
        t821 := t819;
      end else begin
        t820 := Int64($0000000000000000);
        t821 := t820;
      end;
      l4 := t821;
    end else begin
    end;
    t822 := Int64($00000000000000CC);
    if Equal_integer(t0, t822) then begin
      if Equal_integer(t1, t3) then begin
        t823 := Int64($0000000000000001);
        t825 := t823;
      end else begin
        t824 := Int64($0000000000000000);
        t825 := t824;
      end;
      l4 := t825;
    end else begin
    end;
    t826 := Int64($00000000000000CD);
    if Equal_integer(t0, t826) then begin
      if Equal_integer(t1, t3) then begin
        t827 := Int64($0000000000000001);
        t829 := t827;
      end else begin
        t828 := Int64($0000000000000000);
        t829 := t828;
      end;
      l4 := t829;
    end else begin
    end;
    t830 := Int64($00000000000000CE);
    if Equal_integer(t0, t830) then begin
      if Equal_integer(t1, t3) then begin
        t831 := Int64($0000000000000001);
        t833 := t831;
      end else begin
        t832 := Int64($0000000000000000);
        t833 := t832;
      end;
      l4 := t833;
    end else begin
    end;
    t834 := Int64($00000000000000CF);
    if Equal_integer(t0, t834) then begin
      if Equal_integer(t1, t3) then begin
        t835 := Int64($0000000000000001);
        t837 := t835;
      end else begin
        t836 := Int64($0000000000000000);
        t837 := t836;
      end;
      l4 := t837;
    end else begin
    end;
    t838 := Int64($00000000000000D0);
    if Equal_integer(t0, t838) then begin
      if Equal_integer(t1, t3) then begin
        t839 := Int64($0000000000000001);
        t841 := t839;
      end else begin
        t840 := Int64($0000000000000000);
        t841 := t840;
      end;
      l4 := t841;
    end else begin
    end;
    t842 := Int64($00000000000000D1);
    if Equal_integer(t0, t842) then begin
      if Equal_integer(t1, t3) then begin
        t843 := Int64($0000000000000001);
        t845 := t843;
      end else begin
        t844 := Int64($0000000000000000);
        t845 := t844;
      end;
      l4 := t845;
    end else begin
    end;
    t846 := Int64($00000000000000D2);
    if Equal_integer(t0, t846) then begin
      if Equal_integer(t1, t3) then begin
        t847 := Int64($0000000000000001);
        t849 := t847;
      end else begin
        t848 := Int64($0000000000000000);
        t849 := t848;
      end;
      l4 := t849;
    end else begin
    end;
    t850 := Int64($00000000000000D3);
    if Equal_integer(t0, t850) then begin
      if Equal_integer(t1, t3) then begin
        t851 := Int64($0000000000000001);
        t853 := t851;
      end else begin
        t852 := Int64($0000000000000000);
        t853 := t852;
      end;
      l4 := t853;
    end else begin
    end;
    t854 := Int64($00000000000000D4);
    if Equal_integer(t0, t854) then begin
      if Equal_integer(t1, t3) then begin
        t855 := Int64($0000000000000001);
        t857 := t855;
      end else begin
        t856 := Int64($0000000000000000);
        t857 := t856;
      end;
      l4 := t857;
    end else begin
    end;
    t858 := Int64($00000000000000D5);
    if Equal_integer(t0, t858) then begin
      if Equal_integer(t1, t3) then begin
        t859 := Int64($0000000000000001);
        t861 := t859;
      end else begin
        t860 := Int64($0000000000000000);
        t861 := t860;
      end;
      l4 := t861;
    end else begin
    end;
    t862 := Int64($00000000000000D6);
    if Equal_integer(t0, t862) then begin
      if Equal_integer(t1, t3) then begin
        t863 := Int64($0000000000000001);
        t865 := t863;
      end else begin
        t864 := Int64($0000000000000000);
        t865 := t864;
      end;
      l4 := t865;
    end else begin
    end;
    t866 := Int64($00000000000000D7);
    if Equal_integer(t0, t866) then begin
      if Equal_integer(t1, t3) then begin
        t867 := Int64($0000000000000001);
        t869 := t867;
      end else begin
        t868 := Int64($0000000000000000);
        t869 := t868;
      end;
      l4 := t869;
    end else begin
    end;
    t870 := Int64($00000000000000D8);
    if Equal_integer(t0, t870) then begin
      if Equal_integer(t1, t3) then begin
        t871 := Int64($0000000000000001);
        t873 := t871;
      end else begin
        t872 := Int64($0000000000000000);
        t873 := t872;
      end;
      l4 := t873;
    end else begin
    end;
    t874 := Int64($00000000000000D9);
    if Equal_integer(t0, t874) then begin
      if Equal_integer(t1, t3) then begin
        t875 := Int64($0000000000000001);
        t877 := t875;
      end else begin
        t876 := Int64($0000000000000000);
        t877 := t876;
      end;
      l4 := t877;
    end else begin
    end;
    t878 := Int64($00000000000000DA);
    if Equal_integer(t0, t878) then begin
      if Equal_integer(t1, t3) then begin
        t879 := Int64($0000000000000001);
        t881 := t879;
      end else begin
        t880 := Int64($0000000000000000);
        t881 := t880;
      end;
      l4 := t881;
    end else begin
    end;
    t882 := Int64($00000000000000DB);
    if Equal_integer(t0, t882) then begin
      if Equal_integer(t1, t3) then begin
        t883 := Int64($0000000000000001);
        t885 := t883;
      end else begin
        t884 := Int64($0000000000000000);
        t885 := t884;
      end;
      l4 := t885;
    end else begin
    end;
    t886 := Int64($00000000000000DC);
    if Equal_integer(t0, t886) then begin
      if Equal_integer(t1, t3) then begin
        t887 := Int64($0000000000000001);
        t889 := t887;
      end else begin
        t888 := Int64($0000000000000000);
        t889 := t888;
      end;
      l4 := t889;
    end else begin
    end;
    t890 := Int64($00000000000000DD);
    if Equal_integer(t0, t890) then begin
      if Equal_integer(t1, t3) then begin
        t891 := Int64($0000000000000001);
        t893 := t891;
      end else begin
        t892 := Int64($0000000000000000);
        t893 := t892;
      end;
      l4 := t893;
    end else begin
    end;
    t894 := Int64($00000000000000DE);
    if Equal_integer(t0, t894) then begin
      if Equal_integer(t1, t3) then begin
        t895 := Int64($0000000000000001);
        t897 := t895;
      end else begin
        t896 := Int64($0000000000000000);
        t897 := t896;
      end;
      l4 := t897;
    end else begin
    end;
    t898 := Int64($00000000000000DF);
    if Equal_integer(t0, t898) then begin
      if Equal_integer(t1, t3) then begin
        t899 := Int64($0000000000000001);
        t901 := t899;
      end else begin
        t900 := Int64($0000000000000000);
        t901 := t900;
      end;
      l4 := t901;
    end else begin
    end;
    t902 := Int64($00000000000000E0);
    if Equal_integer(t0, t902) then begin
      if Equal_integer(t1, t3) then begin
        t903 := Int64($0000000000000001);
        t905 := t903;
      end else begin
        t904 := Int64($0000000000000000);
        t905 := t904;
      end;
      l4 := t905;
    end else begin
    end;
    t906 := Int64($00000000000000E1);
    if Equal_integer(t0, t906) then begin
      if Equal_integer(t1, t3) then begin
        t907 := Int64($0000000000000001);
        t909 := t907;
      end else begin
        t908 := Int64($0000000000000000);
        t909 := t908;
      end;
      l4 := t909;
    end else begin
    end;
    t910 := Int64($00000000000000E2);
    if Equal_integer(t0, t910) then begin
      if Equal_integer(t1, t3) then begin
        t911 := Int64($0000000000000001);
        t913 := t911;
      end else begin
        t912 := Int64($0000000000000000);
        t913 := t912;
      end;
      l4 := t913;
    end else begin
    end;
    t914 := Int64($00000000000000E3);
    if Equal_integer(t0, t914) then begin
      if Equal_integer(t1, t3) then begin
        t915 := Int64($0000000000000001);
        t917 := t915;
      end else begin
        t916 := Int64($0000000000000000);
        t917 := t916;
      end;
      l4 := t917;
    end else begin
    end;
    t918 := Int64($00000000000000E4);
    if Equal_integer(t0, t918) then begin
      if Equal_integer(t1, t3) then begin
        t919 := Int64($0000000000000001);
        t921 := t919;
      end else begin
        t920 := Int64($0000000000000000);
        t921 := t920;
      end;
      l4 := t921;
    end else begin
    end;
    t922 := Int64($00000000000000E5);
    if Equal_integer(t0, t922) then begin
      if Equal_integer(t1, t3) then begin
        t923 := Int64($0000000000000001);
        t925 := t923;
      end else begin
        t924 := Int64($0000000000000000);
        t925 := t924;
      end;
      l4 := t925;
    end else begin
    end;
    t926 := Int64($00000000000000E6);
    if Equal_integer(t0, t926) then begin
      if Equal_integer(t1, t3) then begin
        t927 := Int64($0000000000000001);
        t929 := t927;
      end else begin
        t928 := Int64($0000000000000000);
        t929 := t928;
      end;
      l4 := t929;
    end else begin
    end;
    t930 := Int64($00000000000000E7);
    if Equal_integer(t0, t930) then begin
      if Equal_integer(t1, t3) then begin
        t931 := Int64($0000000000000001);
        t933 := t931;
      end else begin
        t932 := Int64($0000000000000000);
        t933 := t932;
      end;
      l4 := t933;
    end else begin
    end;
    t934 := Int64($00000000000000E8);
    if Equal_integer(t0, t934) then begin
      if Equal_integer(t1, t3) then begin
        t935 := Int64($0000000000000001);
        t937 := t935;
      end else begin
        t936 := Int64($0000000000000000);
        t937 := t936;
      end;
      l4 := t937;
    end else begin
    end;
    t938 := Int64($00000000000000E9);
    if Equal_integer(t0, t938) then begin
      if Equal_integer(t1, t3) then begin
        t939 := Int64($0000000000000001);
        t941 := t939;
      end else begin
        t940 := Int64($0000000000000000);
        t941 := t940;
      end;
      l4 := t941;
    end else begin
    end;
    t942 := Int64($00000000000000EA);
    if Equal_integer(t0, t942) then begin
      if Equal_integer(t1, t3) then begin
        t943 := Int64($0000000000000001);
        t945 := t943;
      end else begin
        t944 := Int64($0000000000000000);
        t945 := t944;
      end;
      l4 := t945;
    end else begin
    end;
    t946 := Int64($00000000000000EB);
    if Equal_integer(t0, t946) then begin
      if Equal_integer(t1, t3) then begin
        t947 := Int64($0000000000000001);
        t949 := t947;
      end else begin
        t948 := Int64($0000000000000000);
        t949 := t948;
      end;
      l4 := t949;
    end else begin
    end;
    t950 := Int64($00000000000000EC);
    if Equal_integer(t0, t950) then begin
      if Equal_integer(t1, t3) then begin
        t951 := Int64($0000000000000001);
        t953 := t951;
      end else begin
        t952 := Int64($0000000000000000);
        t953 := t952;
      end;
      l4 := t953;
    end else begin
    end;
    t954 := Int64($00000000000000ED);
    if Equal_integer(t0, t954) then begin
      if Equal_integer(t1, t3) then begin
        t955 := Int64($0000000000000001);
        t957 := t955;
      end else begin
        t956 := Int64($0000000000000000);
        t957 := t956;
      end;
      l4 := t957;
    end else begin
    end;
    t958 := Int64($00000000000000EE);
    if Equal_integer(t0, t958) then begin
      if Equal_integer(t1, t3) then begin
        t959 := Int64($0000000000000001);
        t961 := t959;
      end else begin
        t960 := Int64($0000000000000000);
        t961 := t960;
      end;
      l4 := t961;
    end else begin
    end;
    t962 := Int64($00000000000000EF);
    if Equal_integer(t0, t962) then begin
      if Equal_integer(t1, t3) then begin
        t963 := Int64($0000000000000001);
        t965 := t963;
      end else begin
        t964 := Int64($0000000000000000);
        t965 := t964;
      end;
      l4 := t965;
    end else begin
    end;
    t966 := Int64($00000000000000F0);
    if Equal_integer(t0, t966) then begin
      if Equal_integer(t1, t3) then begin
        t967 := Int64($0000000000000001);
        t969 := t967;
      end else begin
        t968 := Int64($0000000000000000);
        t969 := t968;
      end;
      l4 := t969;
    end else begin
    end;
    t970 := Int64($00000000000000F1);
    if Equal_integer(t0, t970) then begin
      if Equal_integer(t1, t3) then begin
        t971 := Int64($0000000000000001);
        t973 := t971;
      end else begin
        t972 := Int64($0000000000000000);
        t973 := t972;
      end;
      l4 := t973;
    end else begin
    end;
    t974 := Int64($00000000000000F2);
    if Equal_integer(t0, t974) then begin
      if Equal_integer(t1, t3) then begin
        t975 := Int64($0000000000000001);
        t977 := t975;
      end else begin
        t976 := Int64($0000000000000000);
        t977 := t976;
      end;
      l4 := t977;
    end else begin
    end;
    t978 := Int64($00000000000000F3);
    if Equal_integer(t0, t978) then begin
      if Equal_integer(t1, t3) then begin
        t979 := Int64($0000000000000001);
        t981 := t979;
      end else begin
        t980 := Int64($0000000000000000);
        t981 := t980;
      end;
      l4 := t981;
    end else begin
    end;
    t982 := Int64($00000000000000F4);
    if Equal_integer(t0, t982) then begin
      if Equal_integer(t1, t3) then begin
        t983 := Int64($0000000000000001);
        t985 := t983;
      end else begin
        t984 := Int64($0000000000000000);
        t985 := t984;
      end;
      l4 := t985;
    end else begin
    end;
    t986 := Int64($00000000000000F5);
    if Equal_integer(t0, t986) then begin
      if Equal_integer(t1, t3) then begin
        t987 := Int64($0000000000000001);
        t989 := t987;
      end else begin
        t988 := Int64($0000000000000000);
        t989 := t988;
      end;
      l4 := t989;
    end else begin
    end;
    t990 := Int64($00000000000000F6);
    if Equal_integer(t0, t990) then begin
      if Equal_integer(t1, t3) then begin
        t991 := Int64($0000000000000001);
        t993 := t991;
      end else begin
        t992 := Int64($0000000000000000);
        t993 := t992;
      end;
      l4 := t993;
    end else begin
    end;
    t994 := Int64($00000000000000F7);
    if Equal_integer(t0, t994) then begin
      if Equal_integer(t1, t3) then begin
        t995 := Int64($0000000000000001);
        t997 := t995;
      end else begin
        t996 := Int64($0000000000000000);
        t997 := t996;
      end;
      l4 := t997;
    end else begin
    end;
    t998 := Int64($00000000000000F8);
    if Equal_integer(t0, t998) then begin
      if Equal_integer(t1, t3) then begin
        t999 := Int64($0000000000000001);
        t1001 := t999;
      end else begin
        t1000 := Int64($0000000000000000);
        t1001 := t1000;
      end;
      l4 := t1001;
    end else begin
    end;
    t1002 := Int64($00000000000000F9);
    if Equal_integer(t0, t1002) then begin
      if Equal_integer(t1, t3) then begin
        t1003 := Int64($0000000000000001);
        t1005 := t1003;
      end else begin
        t1004 := Int64($0000000000000000);
        t1005 := t1004;
      end;
      l4 := t1005;
    end else begin
    end;
    t1006 := Int64($00000000000000FA);
    if Equal_integer(t0, t1006) then begin
      if Equal_integer(t1, t3) then begin
        t1007 := Int64($0000000000000001);
        t1009 := t1007;
      end else begin
        t1008 := Int64($0000000000000000);
        t1009 := t1008;
      end;
      l4 := t1009;
    end else begin
    end;
    t1010 := Int64($00000000000000FB);
    if Equal_integer(t0, t1010) then begin
      if Equal_integer(t1, t3) then begin
        t1011 := Int64($0000000000000001);
        t1013 := t1011;
      end else begin
        t1012 := Int64($0000000000000000);
        t1013 := t1012;
      end;
      l4 := t1013;
    end else begin
    end;
    t1014 := Int64($00000000000000FC);
    if Equal_integer(t0, t1014) then begin
      if Equal_integer(t1, t3) then begin
        t1015 := Int64($0000000000000001);
        t1017 := t1015;
      end else begin
        t1016 := Int64($0000000000000000);
        t1017 := t1016;
      end;
      l4 := t1017;
    end else begin
    end;
    t1018 := Int64($00000000000000FD);
    if Equal_integer(t0, t1018) then begin
      if Equal_integer(t1, t3) then begin
        t1019 := Int64($0000000000000001);
        t1021 := t1019;
      end else begin
        t1020 := Int64($0000000000000000);
        t1021 := t1020;
      end;
      l4 := t1021;
    end else begin
    end;
    t1022 := Int64($00000000000000FE);
    if Equal_integer(t0, t1022) then begin
      if Equal_integer(t1, t3) then begin
        t1023 := Int64($0000000000000001);
        t1025 := t1023;
      end else begin
        t1024 := Int64($0000000000000000);
        t1025 := t1024;
      end;
      l4 := t1025;
    end else begin
    end;
    t1026 := Int64($00000000000000FF);
    if Equal_integer(t0, t1026) then begin
      if Equal_integer(t1, t3) then begin
        t1027 := Int64($0000000000000001);
        t1029 := t1027;
      end else begin
        t1028 := Int64($0000000000000000);
        t1029 := t1028;
      end;
      l4 := t1029;
    end else begin
    end;
  end else begin
  end;
  t1030 := l4;
  Leave_call;
  Result := t1030;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'eq');
  Set_string_lit(1, 'ne');
  t0 := Int64($00000000000000FF);
  t1 := Int64($000000000000002A);
  g0 := t0;
  g1 := t1;
  t2 := Int64($00000000000000FF);
  t3 := Int64($000000000000002A);
  g2 := t2;
  g3 := t3;
  t4 := Int64($00000000000000FF);
  t5 := Int64($0000000000000063);
  g4 := t4;
  g5 := t5;
  t6 := Int64($0000000000000000);
  t7 := Int64($000000000000002A);
  g6 := t6;
  g7 := t7;
  t8 := Int64($00000000000000FF);
  t9 := Int64($000000000000002A);
  t10 := Int64($00000000000000FF);
  t11 := Int64($000000000000002A);
  t12 := f0(t8, t9, t10, t11);
  t13 := Int64($0000000000000000);
  if Not_equal_integer(t12, t13) then begin
    t14 := Int64($0000000000000000);
    t16 := t14;
  end else begin
    t15 := Int64($0000000000000001);
    t16 := t15;
  end;
  Print_string_newline(t16);
  t17 := Int64($00000000000000FF);
  t18 := Int64($000000000000002A);
  t19 := Int64($00000000000000FF);
  t20 := Int64($0000000000000063);
  t21 := f0(t17, t18, t19, t20);
  t22 := Int64($0000000000000000);
  if Not_equal_integer(t21, t22) then begin
    t23 := Int64($0000000000000000);
    t25 := t23;
  end else begin
    t24 := Int64($0000000000000001);
    t25 := t24;
  end;
  Print_string_newline(t25);
  t26 := Int64($00000000000000FF);
  t27 := Int64($000000000000002A);
  t28 := Int64($0000000000000000);
  t29 := Int64($000000000000002A);
  t30 := f0(t26, t27, t28, t29);
  t31 := Int64($0000000000000000);
  if Equal_integer(t30, t31) then begin
    t32 := Int64($0000000000000001);
    t34 := t32;
  end else begin
    t33 := Int64($0000000000000000);
    t34 := t33;
  end;
  t35 := Int64($0000000000000000);
  if Not_equal_integer(t34, t35) then begin
    t36 := Int64($0000000000000001);
    t38 := t36;
  end else begin
    t37 := Int64($0000000000000000);
    t38 := t37;
  end;
  Print_string_newline(t38);
end.
