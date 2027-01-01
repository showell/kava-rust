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
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($0000000000000003);
    if not (Less_signed(t2, t3)) then Break;
    t4 := Int64($0000000000000000);
    g2 := t4;
    t5 := g1;
    g3 := t5;
    while True do begin
      t6 := g2;
      if not (Less_signed(t6, t5)) then Break;
      t8 := g1;
      t9 := Int64($0000000000000003);
      t10 := Multiply_i64(t8, t9, 'kava: i64 overflow'#10, 1);
      t11 := g2;
      t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      g0 := t12;
      t13 := g2;
      t14 := Int64($0000000000000001);
      t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
      g2 := t15;
    end;
    t16 := g1;
    t17 := Int64($0000000000000001);
    t18 := Add_i64(t16, t17, 'kava: i64 overflow'#10, 1);
    g1 := t18;
  end;
  t19 := g0;
  Print_signed_newline(t19);
end.
