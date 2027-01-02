program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64; a1: Int64): Int64; forward;

function f0(a0: Int64; a1: Int64): Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Int64($0000000000000000);
  l1 := t1;
  while True do begin
    t2 := l0;
    l2 := t2;
    t14 := Index(a1, t2, 'kava: index out of bounds'#10, 1);
    l3 := t14;
    t4 := Length(a0);
    if not (Less_signed(t2, t4)) then Break;
    t5 := l1;
    t6 := l0;
    t7 := Index(a1, t6, 'kava: index out of bounds'#10, 1);
    t8 := Add_i64(t5, t7, 'kava: i64 overflow'#10, 1);
    l1 := t8;
    t9 := l0;
    t10 := Int64($0000000000000001);
    t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    l0 := t11;
  end;
  t12 := l1;
  Leave_call;
  Result := t12;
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
  t3 := Int64($000000000000000A);
  t4 := Int64($0000000000000014);
  Make_array(0, 8, [t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($000000000000000A);
  t6 := Int64($0000000000000014);
  Make_array(1, 8, [t5, t6], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000001);
  t2 := f0(t0, t1);
  Print_signed_newline(t2);
end.
