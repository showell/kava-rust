program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
var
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l2 := t0;
  t1 := l1;
  t2 := Int64($0000000000000000);
  if Greater_signed(t1, t2) then begin
    t3 := l0;
    t4 := Index(Int64($0000000000000000), t3, 'kava: index out of bounds'#10, 1);
    l2 := t4;
  end else begin
  end;
  t5 := l2;
  t6 := l0;
  t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
  t8 := Add_i64(t5, t7, 'kava: i64 overflow'#10, 1);
  Leave_call;
  Result := t8;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t6 := Int64($0000000000000001);
  t7 := Int64($0000000000000002);
  Make_array(0, 8, [t6, t7], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000001);
  t2 := f0(t0, t1);
  Print_signed_newline(t2);
  t3 := Int64($0000000000000002);
  t4 := Int64($0000000000000000);
  t5 := f0(t3, t4);
  Print_signed_newline(t5);
end.
