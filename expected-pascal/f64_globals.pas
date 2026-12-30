program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
procedure f0(); forward;

procedure f0();
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($3FE0000000000000);
  t1 := Int64($3FE0000000000000);
  t2 := Add_f64(t0, t1);
  Print_f64_newline(t2);
  t3 := Int64($3FE0000000000000);
  Print_f64_newline(t3);
  Leave_call;
end;

var
  t0: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FE0000000000000);
  g0 := t0;
  f0();
end.
