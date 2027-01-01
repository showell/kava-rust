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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($3FF0000000000000);
  l0 := t0;
  t1 := Int64($3FF0000000000000);
  l1 := t1;
  t2 := Int64($3FE0000000000000);
  l1 := t2;
  t3 := Int64($3FE0000000000000);
  Print_f64_newline(t3);
  t4 := Int64($3FD0000000000000);
  l1 := t4;
  t5 := Int64($3FD0000000000000);
  Print_f64_newline(t5);
  Leave_call;
end;

begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  f0();
end.
