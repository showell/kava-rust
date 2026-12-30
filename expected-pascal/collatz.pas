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
  t14: Int64;
  t15: Int64;
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
  t20: Int64;
  t21: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  l1 := t0;
  t1 := Int64($0000000000000000);
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := Int64($0000000000000001);
    if not (Not_equal_integer(t2, t3)) then Break;
    t4 := l1;
    t5 := Int64($0000000000000002);
    t6 := Remainder_signed(t4, t5, 'kava: division by zero'#10, 1);
    t7 := Int64($0000000000000000);
    if Equal_integer(t6, t7) then begin
      t8 := l1;
      t9 := Int64($0000000000000002);
      t10 := Divide_signed(t8, t9, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
      l1 := t10;
    end else begin
      t11 := l1;
      t12 := l1;
      t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
      t14 := l1;
      t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
      t16 := Int64($0000000000000001);
      t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
      l1 := t17;
    end;
    t18 := l2;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    l2 := t20;
  end;
  t21 := l2;
  Leave_call;
  Result := t21;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000C);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($000000000000000C);
    if not (Less_equal_signed(t2, t3)) then Break;
    t4 := g1;
    t5 := f0(t4);
    Print_signed_newline(t5);
    t6 := g1;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    g1 := t8;
  end;
end.
