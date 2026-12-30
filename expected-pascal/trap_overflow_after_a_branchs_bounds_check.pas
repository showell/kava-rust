program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64; l0: Int64; l1: Int64): Int64; forward;

function f0(a0: Int64; l0: Int64; l1: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l1;
  t1 := Int64($0000000000000001);
  if Equal_integer(t0, t1) then begin
    t2 := l0;
    t3 := Index(a0, t2, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t3);
  end else begin
  end;
  t4 := l0;
  t5 := Int64($0000000000000001);
  t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t6;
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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000007);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  t2 := Int64($7FFFFFFFFFFFFFFF);
  Make_array(1, 8, [t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000000);
  t5 := Index(Int64($0000000000000001), t4, 'kava: index out of bounds'#10, 1);
  t6 := Int64($0000000000000001);
  t7 := f0(t3, t5, t6);
  Print_signed_newline(t7);
  t8 := Int64($0000000000000000);
  t9 := Int64($0000000000000001);
  t10 := Index(Int64($0000000000000001), t9, 'kava: index out of bounds'#10, 1);
  t11 := Int64($0000000000000000);
  t12 := f0(t8, t10, t11);
  Print_signed_newline(t12);
end.
