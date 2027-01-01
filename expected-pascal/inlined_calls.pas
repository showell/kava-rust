program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
    t6 := l2;
    t7 := Int64($0000000000000001);
    t8 := Subtract_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l4 := t8;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t8, t16, 'kava: i64 overflow'#10, 1);
    t18 := Index(a0, t17, 'kava: index out of bounds'#10, 1);
    t20 := Index(a0, t8, 'kava: index out of bounds'#10, 1);
    t21 := Subtract_i64(t18, t20, 'kava: i64 overflow'#10, 1);
    l5 := t21;
    t9 := Multiply_i64(t21, t21, 'kava: i64 overflow'#10, 1);
    t10 := Add_i64(t5, t9, 'kava: i64 overflow'#10, 1);
    l1 := t10;
    t11 := l2;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    l2 := t13;
  end;
  t14 := l1;
  Print_signed_newline(t14);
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000004);
  t3 := Int64($0000000000000009);
  t4 := Int64($0000000000000010);
  Make_array(0, 8, [t0, t1, t2, t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000001);
  g0 := t5;
  t6 := Length(Int64($0000000000000000));
  g2 := t6;
  while True do begin
    t7 := g0;
    t8 := g2;
    if not (Less_signed(t7, t8)) then Break;
    t9 := Int64($0000000000000000);
    t10 := g0;
    t11 := Int64($0000000000000001);
    t12 := Subtract_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    t13 := f0(t9, t12);
    g1 := t13;
    Print_signed_newline(t13);
    t16 := Int64($0000000000000004);
    if Greater_signed(t13, t16) then begin
      t17 := Int64($0000000000000000);
      t18 := g0;
      f1(t17, t18);
    end else begin
    end;
    t19 := g0;
    t20 := Int64($0000000000000001);
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    g0 := t21;
  end;
end.
