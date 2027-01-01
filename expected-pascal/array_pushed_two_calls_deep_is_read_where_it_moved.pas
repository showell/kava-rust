program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(a0: Int64; l0: Int64); forward;

procedure f0(a0: Int64; l0: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := l0;
  l2 := t1;
  while True do begin
    t2 := l1;
    if not (Less_signed(t2, t1)) then Break;
    t4 := Int64($0000000000000001);
    l3 := t4;
    t8 := Int64($0000000000000000);
    l4 := t8;
    t9 := Int64($0000000000000001);
    l5 := t9;
    while True do begin
      t10 := l4;
      t11 := Int64($0000000000000001);
      if not (Less_signed(t10, t11)) then Break;
      t12 := Int64($0000000000000002);
      Push(a0, 8, t12, 'kava: out of memory'#10, 1);
      t13 := l4;
      t14 := Int64($0000000000000001);
      t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
      l4 := t15;
    end;
    t5 := l1;
    t6 := Int64($0000000000000001);
    t7 := Add_i64(t5, t6, 'kava: i64 overflow'#10, 1);
    l1 := t7;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000001);
  f0(t1, t2);
  t3 := Int64($0000000000000000);
  t4 := Index(Int64($0000000000000000), t3, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000001);
  t6 := Index(Int64($0000000000000000), t5, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t6);
end.
