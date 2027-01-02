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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000015);
  Print_signed_newline(t0);
  t1 := Int64($0000000000000003);
  g0 := t1;
  while True do begin
    t2 := g0;
    t3 := Int64($0000000000000000);
    if not (Greater_signed(t2, t3)) then Break;
    t4 := g0;
    t5 := Int64($000000000000000A);
    t6 := Multiply_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    g1 := t6;
    Print_signed_newline(t6);
    t8 := g0;
    t9 := Int64($0000000000000001);
    t10 := Subtract_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    g0 := t10;
  end;
end.
