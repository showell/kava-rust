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
  t20: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  t2 := Int64($0000000000000003);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  g0 := t3;
  t4 := Length(Int64($0000000000000000));
  g1 := t4;
  while True do begin
    t5 := g0;
    t6 := g1;
    if not (Less_signed(t5, t6)) then Break;
    t7 := Int64($0000000000000000);
    g2 := t7;
    t8 := Length(Int64($0000000000000000));
    g3 := t8;
    while True do begin
      t9 := g2;
      t10 := g3;
      if not (Less_signed(t9, t10)) then Break;
      t11 := g0;
      t12 := g2;
      t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
      t14 := Index(Int64($0000000000000000), t13, 'kava: index out of bounds'#10, 1);
      Print_signed_newline(t14);
      t15 := g2;
      t16 := Int64($0000000000000001);
      t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
      g2 := t17;
    end;
    t18 := g0;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g0 := t20;
  end;
end.
