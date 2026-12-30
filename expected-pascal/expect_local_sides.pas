program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
var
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
  t15: Int64;
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
  t20: Int64;
  t21: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l2 := t0;
  t1 := l0;
  l3 := t1;
  t2 := l1;
  l4 := t2;
  while True do begin
    t3 := l3;
    t4 := l4;
    if not (Less_signed(t3, t4)) then Break;
    t5 := l3;
    t6 := l1;
    if not (Less_signed(t5, t6)) then begin
      Diagnostic_text('kava: expect failed (line 6, column 5): got ');
      Diagnostic_signed(t5);
      Diagnostic_text(', expected < ');
      Diagnostic_signed(t6);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t7 := l2;
    t8 := l3;
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    l2 := t9;
    t10 := l2;
    t11 := l0;
    if not (Greater_equal_signed(t10, t11)) then begin
      Diagnostic_text('kava: expect failed (line 8, column 5): got ');
      Diagnostic_signed(t10);
      Diagnostic_text(', expected >= ');
      Diagnostic_signed(t11);
      Diagnostic_text(#10);
      Diagnostic_end(1);
    end;
    t12 := l3;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    l3 := t14;
  end;
  t15 := l2;
  t16 := Int64($0000000000000000);
  if not (Greater_signed(t15, t16)) then begin
    Diagnostic_text('kava: expect failed (line 10, column 3): got ');
    Diagnostic_signed(t15);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t16);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t17 := l2;
  t18 := l0;
  t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
  t20 := l1;
  t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t21;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000002);
  t1 := Int64($0000000000000005);
  t2 := f0(t0, t1);
  Print_signed_newline(t2);
  t3 := Int64($0000000000000028);
  g0 := t3;
  t4 := Int64($0000000000000002);
  g1 := t4;
  t5 := g0;
  t6 := g1;
  if not (Greater_signed(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 16, column 1): got ');
    Diagnostic_signed(t5);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t7 := g0;
  t8 := g1;
  t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t9);
end.
