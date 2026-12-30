program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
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
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  Make_array(1, 4, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000007);
  g0 := t0;
  t1 := Int64($00000000007FFFFF);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  t3 := g1;
  g3 := t3;
  while True do begin
    t4 := g2;
    t5 := g3;
    if not (Less_signed(t4, t5)) then Break;
    t6 := g2;
    Push(Int64($0000000000000000), 8, t6, 'kava: out of memory'#10, 1);
    t7 := g2;
    t8 := Int64($0000000000000001);
    t9 := Add_i64(t7, t8, 'kava: i64 overflow'#10, 1);
    g2 := t9;
  end;
  t10 := Length(Int64($0000000000000000));
  Print_signed_newline(t10);
  t11 := g0;
  Push(Int64($0000000000000001), 4, t11, 'kava: out of memory'#10, 1);
  t12 := g0;
  Push(Int64($0000000000000001), 4, t12, 'kava: out of memory'#10, 1);
  t13 := Length(Int64($0000000000000001));
  Print_signed_newline(t13);
  t14 := g0;
  Push(Int64($0000000000000001), 4, t14, 'kava: out of memory'#10, 1);
  t15 := Length(Int64($0000000000000001));
  Print_signed_newline(t15);
end.
