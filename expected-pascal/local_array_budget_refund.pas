program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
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
  t8: Int64;
  t9: Int64;
  t10: Int64;
  t11: Int64;
  t12: Int64;
  t13: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  Clear(Int64($0000000000000000), 8);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := Int64($0000000000030D40);
  l2 := t1;
  while True do begin
    t2 := l1;
    if not (Less_signed(t2, t1)) then Break;
    t4 := l1;
    t5 := l0;
    t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    Push(Int64($0000000000000000), 8, t6, 'kava: out of memory'#10, 1);
    t7 := l1;
    t8 := Int64($0000000000000001);
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    l1 := t9;
  end;
  t10 := Int64($0000000000030D40);
  t11 := Int64($0000000000000001);
  t12 := Int64($0000000000030D3F);
  t13 := Index(Int64($0000000000000000), t12, 'kava: index out of bounds'#10, 1);
  Clear(Int64($0000000000000000), 8);
  Leave_call;
  Result := t13;
  Exit;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000000);
  g0 := t2;
  t3 := Int64($0000000000000000);
  g1 := t3;
  while True do begin
    t5 := g1;
    t6 := Int64($0000000000000032);
    if not (Less_signed(t5, t6)) then Break;
    t7 := g0;
    t8 := g1;
    t9 := f0(t8);
    t10 := Add_i64(t7, t9, 'kava: i64 overflow'#10, 1);
    g0 := t10;
    t11 := g1;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    g1 := t13;
  end;
  t14 := g0;
  Print_signed_newline(t14);
end.
