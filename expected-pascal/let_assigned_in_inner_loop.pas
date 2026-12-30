program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
  g5: Int64;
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
  t20: Int64;
  t21: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000003);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  t3 := Int64($0000000000000003);
  g3 := t3;
  while True do begin
    t4 := g2;
    t5 := g3;
    if not (Less_signed(t4, t5)) then Break;
    t6 := Int64($0000000000000000);
    g4 := t6;
    t7 := g2;
    g5 := t7;
    while True do begin
      t8 := g4;
      t9 := g5;
      if not (Less_signed(t8, t9)) then Break;
      t10 := g2;
      t11 := Int64($0000000000000003);
      t12 := Multiply_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      t13 := g4;
      t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      g1 := t14;
      t15 := g4;
      t16 := Int64($0000000000000001);
      t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
      g4 := t17;
    end;
    t18 := g2;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g2 := t20;
  end;
  t21 := g1;
  Print_signed_newline(t21);
end.
