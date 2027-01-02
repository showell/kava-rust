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
  t18 := Int64($0000000000000001);
  t19 := Int64($0000000000000002);
  t20 := Int64($0000000000000003);
  Make_array(0, 8, [t18, t19, t20], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Length(Int64($0000000000000000));
  g2 := t1;
  while True do begin
    t2 := g0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := Int64($0000000000000000);
    g1 := t4;
    t5 := Length(Int64($0000000000000000));
    g3 := t5;
    while True do begin
      t6 := g1;
      if not (Less_signed(t6, t5)) then Break;
      t8 := g0;
      t9 := g1;
      t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
      t11 := Index(Int64($0000000000000000), t10, 'kava: index out of bounds'#10, 1);
      Print_signed_newline(t11);
      t12 := g1;
      t13 := Int64($0000000000000001);
      t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      g1 := t14;
    end;
    t15 := g0;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g0 := t17;
  end;
end.
