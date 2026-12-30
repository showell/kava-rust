program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  t3 := Int64($0000000000000000);
  g3 := t3;
  t4 := Int64($0000000000000010);
  g4 := t4;
  while True do begin
    t5 := g3;
    t6 := Int64($0000000000000010);
    if not (Less_signed(t5, t6)) then Break;
    t7 := g0;
    Print_signed_newline(t7);
    t8 := g0;
    t9 := g1;
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    g2 := t10;
    t11 := g1;
    g0 := t11;
    t12 := g2;
    g1 := t12;
    t13 := g3;
    t14 := Int64($0000000000000001);
    t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    g3 := t15;
  end;
end.
