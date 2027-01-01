program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64; l1: Int64): Int64; forward;
procedure f1(l0: Int64; l1: Int64); forward;

function f0(l0: Int64; l1: Int64): Int64;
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
  t0 := l1;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := Int64($3FF0000000000000);
    Leave_call;
    Result := t2;
    Exit;
  end else begin
  end;
  t3 := l0;
  t4 := l0;
  t5 := l1;
  t6 := Int64($0000000000000001);
  t7 := Subtract_narrow(t5, t6, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
  t8 := f0(t4, t7);
  t9 := Multiply_f64(t3, t8);
  Leave_call;
  Result := t9;
  Exit;
end;

procedure f1(l0: Int64; l1: Int64);
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  t1 := l1;
  Print_f64_newline(t1);
  Leave_call;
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
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4027000000000000);
  Print_f64_newline(t0);
  t1 := Int64($401B000000000000);
  Print_f64_newline(t1);
  t2 := Int64($3FE0000000000000);
  t3 := Int64($0000000000000003);
  t4 := f0(t2, t3);
  Print_f64_newline(t4);
  t5 := Int64($000000000000000A);
  t6 := Int64($3FF6A09E667F3BCD);
  f1(t5, t6);
end.
