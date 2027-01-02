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
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t19 := Int64($0000000000000000);
  g0 := t19;
  t0 := Int64($0000000000000000);
  g1 := t0;
  while True do begin
    t1 := g1;
    t2 := Int64($0000000000000003);
    if not (Less_signed(t1, t2)) then Break;
    t3 := Int64($0000000000000000);
    g2 := t3;
    t4 := g1;
    g3 := t4;
    while True do begin
      t5 := g2;
      if not (Less_signed(t5, t4)) then Break;
      t7 := g1;
      t8 := Int64($0000000000000003);
      t9 := Multiply_i64(t7, t8, 'kava: i64 overflow'#10, 1);
      t10 := g2;
      t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
      g0 := t11;
      t12 := g2;
      t13 := Int64($0000000000000001);
      t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      g2 := t14;
    end;
    t15 := g1;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g1 := t17;
  end;
  t18 := g0;
  Print_signed_newline(t18);
end.
