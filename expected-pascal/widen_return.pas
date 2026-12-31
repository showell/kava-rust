program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
function f0(l0: Int64): Int64; forward;
function f1(l0: Int64): Int64; forward;
function f2(l0: Int64): Int64; forward;
procedure f3(l0: Int64; l1: Int64; var r0: Int64; var r1: Int64); forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Leave_call;
  Result := t0;
  Exit;
end;

function f1(l0: Int64): Int64;
var
  l1: Int64;
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  l1 := t0;
  Leave_call;
  Result := t0;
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
  Leave_call;
  Result := t0;
  Exit;
end;

procedure f3(l0: Int64; l1: Int64; var r0: Int64; var r1: Int64);
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  r0 := t0;
  r1 := t1;
  Leave_call;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($00000000000000C8);
  g0 := t0;
  t1 := Int64($00000000000186A0);
  g1 := t1;
  t2 := Int64($00000000000000C8);
  t3 := f0(t2);
  Print_signed_newline(t3);
  t4 := Int64($00000000000000C8);
  t5 := f1(t4);
  Print_signed_newline(t5);
  t6 := Int64($00000000000186A0);
  t7 := f2(t6);
  Print_signed_newline(t7);
  t8 := Int64($00000000000000C8);
  t9 := Int64($00000000000186A0);
  f3(t8, t9, t10, t11);
  g2 := t10;
  g3 := t11;
  Print_signed_newline(t10);
  Print_unsigned_newline(t11);
end.
