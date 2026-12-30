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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_signed(t0, t1) then begin
    t2 := Int64($0000000000000001);
    t9 := t2;
  end else begin
    t3 := Int64($0000000000000001);
    t4 := l0;
    t5 := Int64($0000000000000001);
    t6 := Subtract_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    t7 := f0(t6);
    t8 := Add_i64(t3, t7, 'kava: i64 overflow'#10, 1);
    t9 := t8;
  end;
  Leave_call;
  Result := t9;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($00000000000003E9);
  t1 := f0(t0);
  Print_signed_newline(t1);
end.
