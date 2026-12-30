program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
procedure f0(a0: Int64; l0: Int64); forward;

procedure f0(a0: Int64; l0: Int64);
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
  t1 := l0;
  t2 := Add_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  l1 := t2;
  while True do begin
    t3 := l1;
    t4 := Length(a0);
    if not (Less_signed(t3, t4)) then Break;
    t5 := l1;
    t6 := Int64($0000000000000001);
    Assign_index(a0, t5, t6, 'kava: index out of bounds'#10, 1);
    t7 := l1;
    t8 := l0;
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    l1 := t9;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000003C);
  g0 := t0;
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000001);
  Make_array(0, 8, [t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000002);
  g1 := t3;
  while True do begin
    t4 := g1;
    t5 := Int64($000000000000003C);
    if not (Less_signed(t4, t5)) then Break;
    t6 := Int64($0000000000000000);
    Push(Int64($0000000000000000), 8, t6, 'kava: out of memory'#10, 1);
    t7 := g1;
    t8 := Int64($0000000000000001);
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    g1 := t9;
  end;
  t10 := Int64($0000000000000002);
  g2 := t10;
  while True do begin
    t11 := g2;
    t12 := Int64($000000000000003C);
    if not (Less_signed(t11, t12)) then Break;
    t13 := g2;
    t14 := Index(Int64($0000000000000000), t13, 'kava: index out of bounds'#10, 1);
    t15 := Int64($0000000000000000);
    if Equal_integer(t14, t15) then begin
      t16 := g2;
      Print_signed_newline(t16);
      t17 := Int64($0000000000000000);
      t18 := g2;
      f0(t17, t18);
    end else begin
    end;
    t19 := g2;
    t20 := Int64($0000000000000001);
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    g2 := t21;
  end;
end.
