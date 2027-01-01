program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000001);
  g0 := t1;
  while True do begin
    t2 := g0;
    t3 := Int64($0000000000000064);
    if not (Less_signed(t2, t3)) then Break;
    t4 := g0;
    Push(Int64($0000000000000000), 8, t4, 'kava: out of memory'#10, 1);
    t5 := g0;
    t6 := Int64($0000000000000001);
    t7 := Add_i64(t5, t6, 'kava: i64 overflow'#10, 1);
    g0 := t7;
  end;
  t8 := Int64($0000000000000000);
  g1 := t8;
  while True do begin
    t9 := g1;
    t10 := Int64($00000000000003E8);
    if not (Less_signed(t9, t10)) then Break;
    t11 := Int64($0000000000000000);
    f0(t11);
    t12 := g1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    g1 := t14;
  end;
  t15 := Int64($0000000000000000);
  g2 := t15;
  t16 := Int64($0000000000000000);
  g3 := t16;
  while True do begin
    t17 := g3;
    t18 := Length(Int64($0000000000000000));
    if not (Less_signed(t17, t18)) then Break;
    t19 := g2;
    t20 := g3;
    t21 := Index(Int64($0000000000000000), t20, 'kava: index out of bounds'#10, 1);
    t22 := Add_i64(t19, t21, 'kava: i64 overflow'#10, 1);
    g2 := t22;
    t23 := g3;
    t24 := Int64($0000000000000001);
    t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
    g3 := t25;
  end;
  t26 := Length(Int64($0000000000000000));
  Print_signed_newline(t26);
  t27 := g2;
  Print_signed_newline(t27);
end.
