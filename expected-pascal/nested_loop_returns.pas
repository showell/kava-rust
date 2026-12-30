program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(l0: Int64): Int64; forward;
procedure f1(l0: Int64); forward;

function f0(l0: Int64): Int64;
var
  l1: Int64;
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
  t22: Int64;
  t23: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000001);
  l1 := t0;
  t1 := Int64($0000000000000004);
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := Int64($0000000000000001);
    l3 := t4;
    t5 := Int64($0000000000000004);
    l4 := t5;
    while True do begin
      t6 := l3;
      t7 := l4;
      if not (Less_signed(t6, t7)) then Break;
      t8 := l1;
      t9 := l3;
      t10 := Multiply_i64(t8, t9, 'kava: i64 overflow'#10, 1);
      t11 := l0;
      if Equal_integer(t10, t11) then begin
        t12 := l1;
        t13 := Int64($000000000000000A);
        t14 := Multiply_i64(t12, t13, 'kava: i64 overflow'#10, 1);
        t15 := l3;
        t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
        Leave_call;
        Result := t16;
        Exit;
      end else begin
      end;
      t17 := l3;
      t18 := Int64($0000000000000001);
      t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
      l3 := t19;
    end;
    t20 := l1;
    t21 := Int64($0000000000000001);
    t22 := Add_i64(t20, t21, 'kava: i64 overflow'#10, 1);
    l1 := t22;
  end;
  t23 := Int64($0000000000000000);
  Leave_call;
  Result := t23;
  Exit;
end;

procedure f1(l0: Int64);
var
  l1: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := Int64($0000000000000004);
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := Int64($0000000000000000);
    l3 := t4;
    t5 := Int64($0000000000000004);
    l4 := t5;
    while True do begin
      t6 := l3;
      t7 := l4;
      if not (Less_signed(t6, t7)) then Break;
      t8 := l3;
      t9 := l0;
      if Equal_integer(t8, t9) then begin
        Leave_call;
        Exit;
      end else begin
      end;
      t10 := l1;
      t11 := Int64($000000000000000A);
      t12 := Multiply_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      t13 := l3;
      t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      Print_signed_newline(t14);
      t15 := l3;
      t16 := Int64($0000000000000001);
      t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
      l3 := t17;
    end;
    t18 := l1;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    l1 := t20;
  end;
  Leave_call;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000004);
  g0 := t0;
  t1 := Int64($000000000000000A);
  g1 := t1;
  t2 := Int64($0000000000000006);
  t3 := f0(t2);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000004);
  t5 := f0(t4);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000005);
  t7 := f0(t6);
  Print_signed_newline(t7);
  t8 := Int64($0000000000000002);
  f1(t8);
end.
