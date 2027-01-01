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
  t8: Int64;
  t9: Int64;
  t10: Int64;
  t11: Int64;
  t12: Int64;
  t13: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($0000000000000006);
    if not (Less_unsigned(t1, t2)) then Break;
    t3 := g0;
    t4 := To_f64_unsigned(t3);
    g1 := t4;
    t7 := Multiply_f64(t4, t4);
    t8 := Int64($3FF0000000000000);
    t9 := Add_f64(t7, t8);
    t10 := Sqrt_f64(t9);
    Print_f64_newline(t10);
    t11 := g0;
    t12 := Int64($0000000000000001);
    t13 := Add_narrow(t11, t12, Int64($0000000000000000), Int64($00000000000000FF), 'kava: u8 overflow'#10, 1);
    g0 := t13;
  end;
end.
