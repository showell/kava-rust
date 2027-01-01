program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
procedure f0(a0: Int64; a1: Int64); forward;

procedure f0(a0: Int64; a1: Int64);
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
  t12: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Length(a0);
  l1 := t1;
  while True do begin
    t2 := l0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := l0;
    t5 := l0;
    t6 := Index(a1, t5, 'kava: index out of bounds'#10, 1);
    t7 := l0;
    t8 := Index(a0, t7, 'kava: index out of bounds'#10, 1);
    t9 := Subtract_i64(t6, t8, 'kava: i64 overflow'#10, 1);
    Assign_index(a0, t4, t9, 'kava: index out of bounds'#10, 1);
    t10 := l0;
    t11 := Int64($0000000000000001);
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    l0 := t12;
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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000001);
  Make_array(1, 8, [t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000001);
  g0 := t2;
  while True do begin
    t3 := g0;
    t4 := Int64($00000000000003E8);
    if not (Less_signed(t3, t4)) then Break;
    t5 := g0;
    Push(Int64($0000000000000000), 8, t5, 'kava: out of memory'#10, 1);
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    Push(Int64($0000000000000001), 8, t8, 'kava: out of memory'#10, 1);
    t9 := g0;
    t10 := Int64($0000000000000001);
    t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    g0 := t11;
  end;
  t12 := Int64($0000000000000000);
  g1 := t12;
  while True do begin
    t13 := g1;
    t14 := Int64($0000000000000003);
    if not (Less_signed(t13, t14)) then Break;
    t15 := Int64($0000000000000000);
    t16 := Int64($0000000000000001);
    f0(t15, t16);
    t17 := g1;
    t18 := Int64($0000000000000001);
    t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
    g1 := t19;
  end;
  t20 := Int64($0000000000000000);
  g2 := t20;
  t21 := Int64($0000000000000000);
  g3 := t21;
  t22 := Length(Int64($0000000000000000));
  g4 := t22;
  while True do begin
    t23 := g3;
    if not (Less_signed(t23, t22)) then Break;
    t25 := g2;
    t26 := g3;
    t27 := Index(Int64($0000000000000000), t26, 'kava: index out of bounds'#10, 1);
    t28 := Add_i64(t25, t27, 'kava: i64 overflow'#10, 1);
    g2 := t28;
    t29 := g3;
    t30 := Int64($0000000000000001);
    t31 := Add_i64(t29, t30, 'kava: i64 overflow'#10, 1);
    g3 := t31;
  end;
  t32 := g2;
  Print_signed_newline(t32);
end.
