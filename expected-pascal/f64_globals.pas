program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(); forward;

procedure f0();
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($3FF0000000000000);
  Print_f64_newline(t0);
  t1 := Int64($3FE0000000000000);
  Print_f64_newline(t1);
  Leave_call;
end;

begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  f0();
end.
