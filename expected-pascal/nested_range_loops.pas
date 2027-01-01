program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($0000000000000004);
    if not (Less_signed(t1, t2)) then Break;
    t3 := Int64($0000000000000001);
    g1 := t3;
    while True do begin
      t4 := g1;
      t5 := Int64($0000000000000004);
      if not (Less_signed(t4, t5)) then Break;
      t6 := g0;
      t7 := g1;
      t8 := Multiply_i64(t6, t7, 'kava: i64 overflow'#10, 1);
      g2 := t8;
      Print_signed_newline(t8);
      t10 := g1;
      t11 := Int64($0000000000000001);
      t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
      g1 := t12;
    end;
    t13 := g0;
    t14 := Int64($000000000000000A);
    t15 := Multiply_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    Print_signed_newline(t15);
    t16 := g0;
    t17 := Int64($0000000000000001);
    t18 := Add_i64(t16, t17, 'kava: i64 overflow'#10, 1);
    g0 := t18;
  end;
end.
