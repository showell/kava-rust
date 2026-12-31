program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(): Int64; forward;

function f0(): Int64;
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
  l3: Int64;
  l4: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  t2 := g0;
  l2 := t2;
  while True do begin
    t3 := l1;
    if not (Less_signed(t3, t2)) then Break;
    t5 := l0;
    t6 := l1;
    t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
    t8 := Add_i64(t5, t7, 'kava: i64 overflow'#10, 1);
    l0 := t8;
    t9 := Int64($0000000000000000);
    l3 := t9;
    t10 := g1;
    l4 := t10;
    while True do begin
      t11 := l3;
      if not (Less_signed(t11, t10)) then Break;
      t13 := l0;
      t14 := l3;
      t15 := Index(Int64($0000000000000000), t14, 'kava: index out of bounds'#10, 1);
      t16 := Add_i64(t13, t15, 'kava: i64 overflow'#10, 1);
      l0 := t16;
      t17 := l3;
      t18 := Int64($0000000000000001);
      t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
      l3 := t19;
    end;
    t20 := l1;
    t21 := Int64($0000000000000001);
    t22 := Add_i64(t20, t21, 'kava: i64 overflow'#10, 1);
    l1 := t22;
  end;
  t23 := l0;
  Leave_call;
  Result := t23;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  t1 := Int64($0000000000000014);
  t2 := Int64($000000000000001E);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000002);
  g0 := t3;
  t4 := Int64($000000000000000A);
  g1 := t4;
  t5 := f0();
  Print_signed_newline(t5);
end.
