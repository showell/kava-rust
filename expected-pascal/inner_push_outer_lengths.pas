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
  t21 := Int64($0000000000000001);
  t22 := Int64($0000000000000002);
  Make_array(0, 8, [t21, t22], 'kava: out of memory'#10, 1);
  t23 := Int64($0000000000000005);
  Make_array(1, 8, [t23], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Length(Int64($0000000000000000));
  g2 := t1;
  while True do begin
    t2 := g0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := g0;
    t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t5);
    t6 := g0;
    t7 := Index(Int64($0000000000000001), t6, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t7);
    t8 := Int64($0000000000000000);
    g1 := t8;
    t9 := Length(Int64($0000000000000000));
    g3 := t9;
    while True do begin
      t10 := g1;
      if not (Less_signed(t10, t9)) then Break;
      t12 := g1;
      t13 := Index(Int64($0000000000000000), t12, 'kava: index out of bounds'#10, 1);
      Push(Int64($0000000000000001), 8, t13, 'kava: out of memory'#10, 1);
      t14 := g1;
      t15 := Int64($0000000000000001);
      t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
      g1 := t16;
    end;
    t17 := g0;
    t18 := Int64($0000000000000001);
    t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
    g0 := t19;
  end;
  t20 := Length(Int64($0000000000000001));
  Print_signed_newline(t20);
end.
