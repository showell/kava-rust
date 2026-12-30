program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(a0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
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
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000001);
  l1 := t1;
  while True do begin
    t2 := l1;
    t3 := Length(a0);
    if not (Less_signed(t2, t3)) then Break;
    t4 := l1;
    t5 := Int64($0000000000000001);
    t6 := Subtract_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    t7 := Index(a0, t6, 'kava: index out of bounds'#10, 1);
    l2 := t7;
    t8 := l1;
    t9 := Index(a0, t8, 'kava: index out of bounds'#10, 1);
    l3 := t9;
    t10 := l2;
    t11 := l3;
    if Greater_signed(t10, t11) then begin
      t12 := l1;
      t13 := Int64($0000000000000001);
      t14 := Subtract_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      t15 := l3;
      Assign_index(a0, t14, t15, 'kava: index out of bounds'#10, 1);
      t16 := l1;
      t17 := l2;
      Assign_index(a0, t16, t17, 'kava: index out of bounds'#10, 1);
      t18 := l0;
      t19 := Int64($0000000000000001);
      t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
      l0 := t20;
    end else begin
    end;
    t21 := l1;
    t22 := Int64($0000000000000001);
    t23 := Add_i64(t21, t22, 'kava: i64 overflow'#10, 1);
    l1 := t23;
  end;
  t24 := l0;
  Leave_call;
  Result := t24;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000005);
  t1 := Int64($0000000000000003);
  t2 := Int64($0000000000000009);
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000007);
  t5 := Int64($0000000000000002);
  t6 := Int64($0000000000000008);
  t7 := Int64($0000000000000006);
  t8 := Int64($0000000000000004);
  t9 := Int64($0000000000000000);
  Make_array(0, 8, [t0, t1, t2, t3, t4, t5, t6, t7, t8, t9], 'kava: out of memory'#10, 1);
  t10 := Int64($0000000000000000);
  t11 := f0(t10);
  g0 := t11;
  while True do begin
    t12 := g0;
    t13 := Int64($0000000000000000);
    if not (Greater_signed(t12, t13)) then Break;
    t14 := Int64($0000000000000000);
    t15 := f0(t14);
    g0 := t15;
  end;
  t16 := Int64($0000000000000000);
  g1 := t16;
  while True do begin
    t17 := g1;
    t18 := Length(Int64($0000000000000000));
    if not (Less_signed(t17, t18)) then Break;
    t19 := g1;
    t20 := Index(Int64($0000000000000000), t19, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t20);
    t21 := g1;
    t22 := Int64($0000000000000001);
    t23 := Add_i64(t21, t22, 'kava: i64 overflow'#10, 1);
    g1 := t23;
  end;
end.
