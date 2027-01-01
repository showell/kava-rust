program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(a0: Int64; l0: Int64); forward;
function f1(a0: Int64): Int64; forward;
function f2(): Int64; forward;
procedure f3(a0: Int64; a1: Int64); forward;
function f4(a0: Int64): Int64; forward;

procedure f0(a0: Int64; l0: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l0;
  t2 := Index(a0, t1, 'kava: index out of bounds'#10, 1);
  t3 := Int64($0000000000000001);
  t4 := Add_i64(t2, t3, 'kava: i64 overflow'#10, 1);
  Assign_index(a0, t0, t4, 'kava: index out of bounds'#10, 1);
  Leave_call;
end;

function f1(a0: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  while True do begin
    t2 := l1;
    t3 := Length(a0);
    if not (Less_signed(t2, t3)) then Break;
    t4 := l0;
    t5 := l1;
    t6 := Index(a0, t5, 'kava: index out of bounds'#10, 1);
    t7 := Add_i64(t4, t6, 'kava: i64 overflow'#10, 1);
    l0 := t7;
    t8 := l1;
    t9 := Int64($0000000000000001);
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    l1 := t10;
  end;
  t11 := l0;
  Leave_call;
  Result := t11;
  Exit;
end;

function f2(): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(Int64($0000000000000000), t0, 'kava: index out of bounds'#10, 1);
  Leave_call;
  Result := t1;
  Exit;
end;

procedure f3(a0: Int64; a1: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Index(a0, t1, 'kava: index out of bounds'#10, 1);
  t3 := Int64($0000000000000000);
  t4 := Index(a1, t3, 'kava: index out of bounds'#10, 1);
  t5 := Add_i64(t2, t4, 'kava: i64 overflow'#10, 1);
  Assign_index(a0, t0, t5, 'kava: index out of bounds'#10, 1);
  Leave_call;
end;

function f4(a0: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
  l3: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t3 := Int64($0000000000000000);
  l0 := t3;
  t4 := Int64($0000000000000000);
  l1 := t4;
  while True do begin
    t5 := l1;
    t6 := Length(a0);
    if not (Less_signed(t5, t6)) then Break;
    t7 := l0;
    t8 := l1;
    t9 := Index(a0, t8, 'kava: index out of bounds'#10, 1);
    t10 := Add_i64(t7, t9, 'kava: i64 overflow'#10, 1);
    l0 := t10;
    t11 := l1;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    l1 := t13;
  end;
  t0 := l0;
  t14 := Int64($0000000000000000);
  l2 := t14;
  t15 := Int64($0000000000000000);
  l3 := t15;
  while True do begin
    t16 := l3;
    t17 := Length(a0);
    if not (Less_signed(t16, t17)) then Break;
    t18 := l2;
    t19 := l3;
    t20 := Index(a0, t19, 'kava: index out of bounds'#10, 1);
    t21 := Add_i64(t18, t20, 'kava: i64 overflow'#10, 1);
    l2 := t21;
    t22 := l3;
    t23 := Int64($0000000000000001);
    t24 := Add_i64(t22, t23, 'kava: i64 overflow'#10, 1);
    l3 := t24;
  end;
  t1 := l2;
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t2;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  t1 := Int64($0000000000000014);
  t2 := Int64($000000000000001E);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Length(Int64($0000000000000000));
  Print_signed_newline(t3);
  t4 := Int64($0000000000000000);
  t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
  t6 := Int64($0000000000000002);
  t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
  t8 := Add_i64(t5, t7, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t8);
  t9 := Int64($0000000000000001);
  t10 := Int64($0000000000000019);
  Assign_index(Int64($0000000000000000), t9, t10, 'kava: index out of bounds'#10, 1);
  t11 := Int64($0000000000000001);
  t12 := Index(Int64($0000000000000000), t11, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t12);
  t13 := Int64($0000000000000000);
  t14 := Int64($0000000000000002);
  f0(t13, t14);
  t15 := Int64($0000000000000002);
  t16 := Index(Int64($0000000000000000), t15, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t16);
  t17 := Int64($0000000000000000);
  t18 := f1(t17);
  Print_signed_newline(t18);
  t19 := f2();
  Print_signed_newline(t19);
  t20 := Int64($0000000000000000);
  t21 := Int64($0000000000000000);
  f3(t20, t21);
  t22 := Int64($0000000000000000);
  t23 := Index(Int64($0000000000000000), t22, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t23);
  t24 := Int64($0000000000000000);
  t25 := f4(t24);
  Print_signed_newline(t25);
end.
