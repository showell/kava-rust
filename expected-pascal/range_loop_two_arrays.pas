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
  t30 := Int64($0000000000000000);
  Make_array(0, 8, [t30], 'kava: out of memory'#10, 1);
  t31 := Int64($0000000000000001);
  Make_array(1, 8, [t31], 'kava: out of memory'#10, 1);
  t32 := Int64($0000000000000001);
  g0 := t32;
  while True do begin
    t0 := g0;
    t1 := Int64($00000000000003E8);
    if not (Less_signed(t0, t1)) then Break;
    t2 := g0;
    Push(Int64($0000000000000000), 8, t2, 'kava: out of memory'#10, 1);
    t3 := g0;
    t4 := Int64($0000000000000001);
    t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
    Push(Int64($0000000000000001), 8, t5, 'kava: out of memory'#10, 1);
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    g0 := t8;
  end;
  t9 := Int64($0000000000000000);
  g1 := t9;
  while True do begin
    t10 := g1;
    t11 := Int64($0000000000000003);
    if not (Less_signed(t10, t11)) then Break;
    t12 := Int64($0000000000000000);
    t13 := Int64($0000000000000001);
    f0(t12, t13);
    t14 := g1;
    t15 := Int64($0000000000000001);
    t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
    g1 := t16;
  end;
  t17 := Int64($0000000000000000);
  g2 := t17;
  t18 := Int64($0000000000000000);
  g3 := t18;
  t19 := Length(Int64($0000000000000000));
  g4 := t19;
  while True do begin
    t20 := g3;
    if not (Less_signed(t20, t19)) then Break;
    t22 := g2;
    t23 := g3;
    t24 := Index(Int64($0000000000000000), t23, 'kava: index out of bounds'#10, 1);
    t25 := Add_i64(t22, t24, 'kava: i64 overflow'#10, 1);
    g2 := t25;
    t26 := g3;
    t27 := Int64($0000000000000001);
    t28 := Add_i64(t26, t27, 'kava: i64 overflow'#10, 1);
    g3 := t28;
  end;
  t29 := g2;
  Print_signed_newline(t29);
end.
