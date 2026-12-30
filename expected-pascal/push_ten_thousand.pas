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
  t22: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000002710);
  g0 := t0;
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($0000000000002710);
  g2 := t2;
  while True do begin
    t3 := g1;
    t4 := g2;
    if not (Less_signed(t3, t4)) then Break;
    t5 := g1;
    Push(Int64($0000000000000000), 8, t5, 'kava: out of memory'#10, 1);
    t6 := g1;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    g1 := t8;
  end;
  t9 := Int64($0000000000000000);
  g3 := t9;
  t10 := Int64($0000000000000000);
  g4 := t10;
  t11 := Length(Int64($0000000000000000));
  g5 := t11;
  while True do begin
    t12 := g4;
    t13 := g5;
    if not (Less_signed(t12, t13)) then Break;
    t14 := g3;
    t15 := g4;
    t16 := Index(Int64($0000000000000000), t15, 'kava: index out of bounds'#10, 1);
    t17 := Add_i64(t14, t16, 'kava: i64 overflow'#10, 1);
    g3 := t17;
    t18 := g4;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g4 := t20;
  end;
  t21 := Length(Int64($0000000000000000));
  Print_signed_newline(t21);
  t22 := g3;
  Print_signed_newline(t22);
end.
