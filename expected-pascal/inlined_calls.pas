program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
function f0(a0: Int64; l0: Int64): Int64; forward;
procedure f1(a0: Int64; l0: Int64); forward;

function f0(a0: Int64; l0: Int64): Int64;
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  t3 := Index(a0, t2, 'kava: index out of bounds'#10, 1);
  t4 := l0;
  t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
  t6 := Subtract_i64(t3, t5, 'kava: i64 overflow'#10, 1);
  l1 := t6;
  t9 := Multiply_i64(t6, t6, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t9;
  Exit;
end;

procedure f1(a0: Int64; l0: Int64);
var
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
  l5: Int64;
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
  l1 := t0;
  t1 := l0;
  l2 := t1;
  t2 := Length(a0);
  l3 := t2;
  while True do begin
    t3 := l2;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l1;
    t6 := a0;
    t7 := l2;
    t8 := Int64($0000000000000001);
    t9 := Subtract_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    l4 := t9;
    t17 := Int64($0000000000000001);
    t18 := Add_i64(t9, t17, 'kava: i64 overflow'#10, 1);
    t19 := Index(a0, t18, 'kava: index out of bounds'#10, 1);
    t21 := Index(a0, t9, 'kava: index out of bounds'#10, 1);
    t22 := Subtract_i64(t19, t21, 'kava: i64 overflow'#10, 1);
    l5 := t22;
    t10 := Multiply_i64(t22, t22, 'kava: i64 overflow'#10, 1);
    t11 := Add_i64(t5, t10, 'kava: i64 overflow'#10, 1);
    l1 := t11;
    t12 := l2;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    l2 := t14;
  end;
  t15 := l1;
  Print_signed_newline(t15);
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000004);
  t3 := Int64($0000000000000009);
  t4 := Int64($0000000000000010);
  Make_array(0, 8, [t0, t1, t2, t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000004);
  g0 := t5;
  t6 := Int64($0000000000000001);
  g1 := t6;
  t7 := Length(Int64($0000000000000000));
  g3 := t7;
  while True do begin
    t8 := g1;
    t9 := g3;
    if not (Less_signed(t8, t9)) then Break;
    t10 := Int64($0000000000000000);
    t11 := g1;
    t12 := Int64($0000000000000001);
    t13 := Subtract_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    t14 := f0(t10, t13);
    g2 := t14;
    Print_signed_newline(t14);
    t17 := g0;
    if Greater_signed(t14, t17) then begin
      t18 := Int64($0000000000000000);
      t19 := g1;
      f1(t18, t19);
    end else begin
    end;
    t20 := g1;
    t21 := Int64($0000000000000001);
    t22 := Add_i64(t20, t21, 'kava: i64 overflow'#10, 1);
    g1 := t22;
  end;
end.
