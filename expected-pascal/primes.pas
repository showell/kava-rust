program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t18 := Int64($0000000000000001);
  t19 := Int64($0000000000000001);
  Make_array(0, 8, [t18, t19], 'kava: out of memory'#10, 1);
  t20 := Int64($0000000000000002);
  g0 := t20;
  while True do begin
    t0 := g0;
    t1 := Int64($000000000000003C);
    if not (Less_signed(t0, t1)) then Break;
    t2 := Int64($0000000000000000);
    Push(Int64($0000000000000000), 8, t2, 'kava: out of memory'#10, 1);
    t3 := g0;
    t4 := Int64($0000000000000001);
    t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
    g0 := t5;
  end;
  t6 := Int64($0000000000000002);
  g1 := t6;
  while True do begin
    t7 := g1;
    t8 := Int64($000000000000003C);
    if not (Less_signed(t7, t8)) then Break;
    t9 := g1;
    t10 := Index(Int64($0000000000000000), t9, 'kava: index out of bounds'#10, 1);
    t11 := Int64($0000000000000000);
    if Equal_integer(t10, t11) then begin
      t12 := g1;
      Print_signed_newline(t12);
      t13 := Int64($0000000000000000);
      t14 := g1;
      f0(t13, t14);
    end else begin
    end;
    t15 := g1;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g1 := t17;
  end;
end.
