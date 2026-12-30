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
  t21: Int64;
  t22: Int64;
  t23: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000005);
  Make_array(1, 8, [t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  g0 := t3;
  t4 := Length(Int64($0000000000000000));
  g1 := t4;
  while True do begin
    t5 := g0;
    t6 := g1;
    if not (Less_signed(t5, t6)) then Break;
    t7 := g0;
    t8 := Index(Int64($0000000000000000), t7, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t8);
    t9 := g0;
    t10 := Index(Int64($0000000000000001), t9, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t10);
    t11 := Int64($0000000000000000);
    g2 := t11;
    t12 := Length(Int64($0000000000000000));
    g3 := t12;
    while True do begin
      t13 := g2;
      t14 := g3;
      if not (Less_signed(t13, t14)) then Break;
      t15 := g2;
      t16 := Index(Int64($0000000000000000), t15, 'kava: index out of bounds'#10, 1);
      Push(Int64($0000000000000001), 8, t16, 'kava: out of memory'#10, 1);
      t17 := g2;
      t18 := Int64($0000000000000001);
      t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
      g2 := t19;
    end;
    t20 := g0;
    t21 := Int64($0000000000000001);
    t22 := Add_i64(t20, t21, 'kava: i64 overflow'#10, 1);
    g0 := t22;
  end;
  t23 := Length(Int64($0000000000000001));
  Print_signed_newline(t23);
end.
