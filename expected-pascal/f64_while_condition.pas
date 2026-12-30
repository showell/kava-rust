program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4024000000000000);
  g0 := t0;
  t1 := Int64($3FF0000000000000);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($4024000000000000);
    if not (Less_f64(t2, t3)) then Break;
    t4 := g1;
    t5 := Int64($4000000000000000);
    t6 := Multiply_f64(t4, t5);
    g1 := t6;
    t7 := g1;
    Print_f64_newline(t7);
  end;
end.
