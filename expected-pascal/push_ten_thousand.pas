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
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($0000000000002710);
    if not (Less_signed(t1, t2)) then Break;
    t3 := g0;
    Push(Int64($0000000000000000), 8, t3, 'kava: out of memory'#10, 1);
    t4 := g0;
    t5 := Int64($0000000000000001);
    t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    g0 := t6;
  end;
  t7 := Int64($0000000000000000);
  g1 := t7;
  t8 := Int64($0000000000000000);
  g2 := t8;
  t9 := Length(Int64($0000000000000000));
  g3 := t9;
  while True do begin
    t10 := g2;
    if not (Less_signed(t10, t9)) then Break;
    t12 := g1;
    t13 := g2;
    t14 := Index(Int64($0000000000000000), t13, 'kava: index out of bounds'#10, 1);
    t15 := Add_i64(t12, t14, 'kava: i64 overflow'#10, 1);
    g1 := t15;
    t16 := g2;
    t17 := Int64($0000000000000001);
    t18 := Add_i64(t16, t17, 'kava: i64 overflow'#10, 1);
    g2 := t18;
  end;
  t19 := Length(Int64($0000000000000000));
  Print_signed_newline(t19);
  t20 := g1;
  Print_signed_newline(t20);
end.
