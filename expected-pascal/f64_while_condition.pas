program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  t6 := Int64($3FF0000000000000);
  g0 := t6;
  while True do begin
    t0 := g0;
    t1 := Int64($4024000000000000);
    if not (Less_f64(t0, t1)) then Break;
    t2 := g0;
    t3 := Int64($4000000000000000);
    t4 := Multiply_f64(t2, t3);
    g0 := t4;
    Print_f64_newline(t4);
  end;
end.
