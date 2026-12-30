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
  t0 := Int64($0000000000000000);
  t1 := Index(Int64($0000000000000000), t0, 'kava: index out of bounds'#10, 1);
  l1 := t1;
  t2 := l0;
  t3 := g1;
  if Greater_signed(t2, t3) then begin
    t4 := l1;
    t5 := g0;
    t6 := Multiply_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    t8 := t6;
  end else begin
    t7 := g1;
    t8 := t7;
  end;
  l2 := t8;
  t9 := l2;
  t10 := l1;
  t11 := g0;
  t12 := Multiply_i64(t10, t11, 'kava: i64 overflow'#10, 1);
  t13 := Add_i64(t9, t12, 'kava: i64 overflow'#10, 1);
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
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000005);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000003);
  g0 := t1;
  t2 := Int64($0000000000000000);
  g1 := t2;
  t3 := Int64($0000000000000001);
  t4 := f0(t3);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000000);
  t6 := f0(t5);
  Print_signed_newline(t6);
end.
