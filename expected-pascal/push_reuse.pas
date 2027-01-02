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
  t26 := Int64($0000000000000000);
  Make_array(0, 8, [t26], 'kava: out of memory'#10, 1);
  t27 := Int64($0000000000000001);
  g0 := t27;
  while True do begin
    t0 := g0;
    t1 := Int64($0000000000000064);
    if not (Less_signed(t0, t1)) then Break;
    t2 := g0;
    Push(Int64($0000000000000000), 8, t2, 'kava: out of memory'#10, 1);
    t3 := g0;
    t4 := Int64($0000000000000001);
    t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
    g0 := t5;
  end;
  t6 := Int64($0000000000000000);
  g1 := t6;
  while True do begin
    t7 := g1;
    t8 := Int64($00000000000003E8);
    if not (Less_signed(t7, t8)) then Break;
    t9 := Int64($0000000000000000);
    f0(t9);
    t10 := g1;
    t11 := Int64($0000000000000001);
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    g1 := t12;
  end;
  t13 := Int64($0000000000000000);
  g2 := t13;
  t14 := Int64($0000000000000000);
  g3 := t14;
  while True do begin
    t15 := g3;
    t16 := Length(Int64($0000000000000000));
    if not (Less_signed(t15, t16)) then Break;
    t17 := g2;
    t18 := g3;
    t19 := Index(Int64($0000000000000000), t18, 'kava: index out of bounds'#10, 1);
    t20 := Add_i64(t17, t19, 'kava: i64 overflow'#10, 1);
    g2 := t20;
    t21 := g3;
    t22 := Int64($0000000000000001);
    t23 := Add_i64(t21, t22, 'kava: i64 overflow'#10, 1);
    g3 := t23;
  end;
  t24 := Length(Int64($0000000000000000));
  Print_signed_newline(t24);
  t25 := g2;
  Print_signed_newline(t25);
end.
