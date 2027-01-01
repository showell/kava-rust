program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(l0: Int64); forward;
function f1(): Int64; forward;
function f2(l0: Int64): Int64; forward;

procedure f0(l0: Int64);
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Length(Int64($0000000000000000));
  t1 := Int64($0000000000000001);
  t2 := Subtract_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  t3 := Index(Int64($0000000000000000), t2, 'kava: index out of bounds'#10, 1);
  t4 := Index(Int64($0000000000000001), t2, 'kava: index out of bounds'#10, 1);
  l1 := t3;
  l2 := t4;
  t6 := l0;
  t7 := Add_f64(t3, t6);
  t9 := Int64($0000000000000001);
  t10 := Add_i64(t4, t9, 'kava: i64 overflow'#10, 1);
  l3 := t7;
  l4 := t10;
  Push(Int64($0000000000000000), 8, t7, 'kava: out of memory'#10, 1);
  Push(Int64($0000000000000001), 8, t10, 'kava: out of memory'#10, 1);
  Print_signed_newline(t10);
  Leave_call;
end;

function f1(): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Length(Int64($0000000000000000));
  Leave_call;
  Result := t0;
  Exit;
end;

function f2(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($4000000000000000);
  t2 := Multiply_f64(t0, t1);
  Leave_call;
  Result := t2;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [t1], 'kava: out of memory'#10, 1);
  t2 := Int64($3FE0000000000000);
  f0(t2);
  t3 := Int64($3FE0000000000000);
  f0(t3);
  t4 := f1();
  Print_signed_newline(t4);
end.
