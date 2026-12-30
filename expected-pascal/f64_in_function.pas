program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(); forward;

procedure f0();
var
  l0: Int64;
  l1: Int64;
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
  t0 := Int64($3FF0000000000000);
  l0 := t0;
  t1 := l0;
  l1 := t1;
  t2 := l1;
  t3 := Int64($4000000000000000);
  t4 := Divide_f64(t2, t3);
  l1 := t4;
  t5 := l1;
  Print_f64_newline(t5);
  t6 := l1;
  t7 := Int64($4000000000000000);
  t8 := Divide_f64(t6, t7);
  l1 := t8;
  t9 := l1;
  Print_f64_newline(t9);
  Leave_call;
end;

begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  f0();
end.
