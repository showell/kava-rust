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
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000001);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000002);
  g0 := t2;
  while True do begin
    t3 := g0;
    t4 := Int64($000000000000003C);
    if not (Less_signed(t3, t4)) then Break;
    t5 := Int64($0000000000000000);
    Push(Int64($0000000000000000), 8, t5, 'kava: out of memory'#10, 1);
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    g0 := t8;
  end;
  t9 := Int64($0000000000000002);
  g1 := t9;
  while True do begin
    t10 := g1;
    t11 := Int64($000000000000003C);
    if not (Less_signed(t10, t11)) then Break;
    t12 := g1;
    t13 := Index(Int64($0000000000000000), t12, 'kava: index out of bounds'#10, 1);
    t14 := Int64($0000000000000000);
    if Equal_integer(t13, t14) then begin
      t15 := g1;
      Print_signed_newline(t15);
      t16 := Int64($0000000000000000);
      t17 := g1;
      f0(t16, t17);
    end else begin
    end;
    t18 := g1;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g1 := t20;
  end;
end.
