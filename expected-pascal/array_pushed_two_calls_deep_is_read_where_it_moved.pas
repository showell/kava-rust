program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
procedure f0(a0: Int64; l0: Int64); forward;
procedure f1(a0: Int64; l0: Int64); forward;

procedure f0(a0: Int64; l0: Int64);
var
  l1: Int64;
  l2: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := l0;
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := Int64($0000000000000002);
    Push(a0, 8, t4, 'kava: out of memory'#10, 1);
    t5 := l1;
    t6 := Int64($0000000000000001);
    t7 := Add_i64(t5, t6, 'kava: i64 overflow'#10, 1);
    l1 := t7;
  end;
  Leave_call;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := l0;
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := a0;
    t5 := Int64($0000000000000001);
    l3 := t5;
    t9 := Int64($0000000000000000);
    l4 := t9;
    t10 := l3;
    l5 := t10;
    while True do begin
      t11 := l4;
      t12 := l5;
      if not (Less_signed(t11, t12)) then Break;
      t13 := Int64($0000000000000002);
      Push(a0, 8, t13, 'kava: out of memory'#10, 1);
      t14 := l4;
      t15 := Int64($0000000000000001);
      t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
      l4 := t16;
    end;
    t6 := l1;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l1 := t8;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t1 := Int64($0000000000000001);
  Make_array(0, 8, [t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000001);
  f1(t2, t3);
  t4 := Int64($0000000000000000);
  t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000001);
  t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t7);
end.
