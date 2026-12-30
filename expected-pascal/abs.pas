program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Less_equal_f64(t0, t1) then begin
    t2 := Int64($0000000000000000);
    t3 := l0;
    t4 := Subtract_f64(t2, t3);
    t6 := t4;
  end else begin
    t5 := l0;
    t6 := t5;
  end;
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
  t0 := Int64($C00A000000000000);
  g0 := t0;
  t1 := Int64($3FF8000000000000);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  t3 := Int64($BFF0000000000000);
  t4 := Int64($0000000000000000);
  t5 := Divide_f64(t3, t4);
  g3 := t5;
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000000);
  t8 := Divide_f64(t6, t7);
  g4 := t8;
  t9 := Int64($C00A000000000000);
  t10 := f0(t9);
  Print_f64_newline(t10);
  t11 := Int64($3FF8000000000000);
  t12 := f0(t11);
  Print_f64_newline(t12);
  t13 := Int64($0000000000000000);
  t14 := f0(t13);
  Print_f64_newline(t14);
  t15 := Int64($8000000000000000);
  t16 := f0(t15);
  Print_f64_newline(t16);
  t17 := g3;
  t18 := f0(t17);
  Print_f64_newline(t18);
  t19 := g4;
  t20 := f0(t19);
  Print_f64_newline(t20);
end.
