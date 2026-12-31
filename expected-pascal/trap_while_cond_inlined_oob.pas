program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64; l0: Int64): Int64; forward;
function f1(a0: Int64; a1: Int64): Int64; forward;

function f0(a0: Int64; l0: Int64): Int64;
var
  l1: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Index(a0, t0, 'kava: index out of bounds'#10, 1);
  l1 := t1;
  t2 := l0;
  Leave_call;
  Result := t2;
  Exit;
end;

function f1(a0: Int64; a1: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
  l2: Int64;
  l3: Int64;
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
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  while True do begin
    t2 := a1;
    t3 := l0;
    l2 := t3;
    t15 := Index(a1, t3, 'kava: index out of bounds'#10, 1);
    l3 := t15;
    t5 := Length(a0);
    if not (Less_signed(t3, t5)) then Break;
    t6 := l1;
    t7 := l0;
    t8 := Index(a1, t7, 'kava: index out of bounds'#10, 1);
    t9 := Add_i64(t6, t8, 'kava: i64 overflow'#10, 1);
    l1 := t9;
    t10 := l0;
    t11 := Int64($0000000000000001);
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    l0 := t12;
  end;
  t13 := l1;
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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  t1 := Int64($0000000000000014);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($000000000000000A);
  t3 := Int64($0000000000000014);
  Make_array(1, 8, [t2, t3], 'kava: out of memory'#10, 1);
  t4 := Int64($0000000000000000);
  t5 := Int64($0000000000000001);
  t6 := f1(t4, t5);
  Print_signed_newline(t6);
end.
