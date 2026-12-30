program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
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
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_signed(t0, t1) then begin
    t2 := l0;
    t12 := t2;
  end else begin
    t3 := l0;
    t4 := Int64($0000000000000001);
    t5 := Subtract_i64(t3, t4, 'kava: i64 overflow'#10, 1);
    t6 := f0(t5);
    t7 := l0;
    t8 := Int64($0000000000000002);
    t9 := Subtract_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    t10 := f0(t9);
    t11 := Add_i64(t6, t10, 'kava: i64 overflow'#10, 1);
    t12 := t11;
  end;
  Leave_call;
  Result := t12;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000F);
  t1 := f0(t0);
  Print_signed_newline(t1);
end.
