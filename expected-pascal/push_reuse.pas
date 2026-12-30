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
procedure f0(a0: Int64); forward;

procedure f0(a0: Int64);
var
  l0: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  while True do begin
    t1 := l0;
    t2 := Length(a0);
    if not (Less_signed(t1, t2)) then Break;
    t3 := l0;
    t4 := l0;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    t6 := Int64($0000000000000001);
    t7 := Add_i64(t5, t6, 'kava: i64 overflow'#10, 1);
    Assign_index(a0, t3, t7, 'kava: index out of bounds'#10, 1);
    t8 := l0;
    t9 := Int64($0000000000000001);
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    l0 := t10;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000064);
  g0 := t0;
  t1 := Int64($00000000000003E8);
  g1 := t1;
  t2 := Int64($0000000000000000);
  Make_array(0, 8, [t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000001);
  g2 := t3;
  while True do begin
    t4 := g2;
    t5 := Int64($0000000000000064);
    if not (Less_signed(t4, t5)) then Break;
    t6 := g2;
    Push(Int64($0000000000000000), 8, t6, 'kava: out of memory'#10, 1);
    t7 := g2;
    t8 := Int64($0000000000000001);
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    g2 := t9;
  end;
  t10 := Int64($0000000000000000);
  g3 := t10;
  while True do begin
    t11 := g3;
    t12 := Int64($00000000000003E8);
    if not (Less_signed(t11, t12)) then Break;
    t13 := Int64($0000000000000000);
    f0(t13);
    t14 := g3;
    t15 := Int64($0000000000000001);
    t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
    g3 := t16;
  end;
  t17 := Int64($0000000000000000);
  g4 := t17;
  t18 := Int64($0000000000000000);
  g5 := t18;
  while True do begin
    t19 := g5;
    t20 := Length(Int64($0000000000000000));
    if not (Less_signed(t19, t20)) then Break;
    t21 := g4;
    t22 := g5;
    t23 := Index(Int64($0000000000000000), t22, 'kava: index out of bounds'#10, 1);
    t24 := Add_i64(t21, t23, 'kava: i64 overflow'#10, 1);
    g4 := t24;
    t25 := g5;
    t26 := Int64($0000000000000001);
    t27 := Add_i64(t25, t26, 'kava: i64 overflow'#10, 1);
    g5 := t27;
  end;
  t28 := Length(Int64($0000000000000000));
  Print_signed_newline(t28);
  t29 := g4;
  Print_signed_newline(t29);
end.
