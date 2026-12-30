program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
function f0(l0: Int64; l1: Int64; l2: Int64): Int64; forward;
function f1(l0: Int64; l1: Int64): Int64; forward;
procedure f2(l0: Int64; l1: Int64); forward;

function f0(l0: Int64; l1: Int64; l2: Int64): Int64;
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
  t0 := l0;
  t1 := To_f64_unsigned(t0);
  t2 := l1;
  t3 := Multiply_f64(t1, t2);
  t4 := l2;
  t5 := To_f64_signed(t4);
  t6 := Add_f64(t3, t5);
  Leave_call;
  Result := t6;
  Exit;
end;

function f1(l0: Int64; l1: Int64): Int64;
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
  t8 := f1(t4, t7);
  t9 := Multiply_f64(t3, t8);
  Leave_call;
  Result := t9;
  Exit;
end;

procedure f2(l0: Int64; l1: Int64);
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000003);
  g0 := t0;
  t1 := Int64($3FE0000000000000);
  g1 := t1;
  t2 := Int64($000000000000000A);
  g2 := t2;
  t3 := Int64($0000000000000003);
  t4 := Int64($3FE0000000000000);
  t5 := Int64($000000000000000A);
  t6 := f0(t3, t4, t5);
  Print_f64_newline(t6);
  t7 := Int64($0000000000000003);
  t8 := Int64($3FE0000000000000);
  t9 := Int64($000000000000000A);
  t10 := f0(t7, t8, t9);
  t11 := Int64($4000000000000000);
  t12 := Divide_f64(t10, t11);
  t13 := Int64($3FF0000000000000);
  t14 := Add_f64(t12, t13);
  Print_f64_newline(t14);
  t15 := Int64($3FE0000000000000);
  t16 := Int64($0000000000000003);
  t17 := f1(t15, t16);
  Print_f64_newline(t17);
  t18 := Int64($000000000000000A);
  t19 := Int64($4000000000000000);
  t20 := Sqrt_f64(t19);
  f2(t18, t20);
end.
