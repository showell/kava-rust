program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
  t2 := Int64($000000000000000A);
  t3 := Int64($0000000000000014);
  t4 := Int64($000000000000001E);
  Make_array(1, 8, [t2, t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000000);
  g0 := t5;
  t6 := Length(Int64($0000000000000000));
  g1 := t6;
  while True do begin
    t7 := g0;
    t8 := g1;
    if not (Less_signed(t7, t8)) then Break;
    t9 := g0;
    t10 := g0;
    t11 := Index(Int64($0000000000000001), t10, 'kava: index out of bounds'#10, 1);
    t12 := g0;
    t13 := Index(Int64($0000000000000000), t12, 'kava: index out of bounds'#10, 1);
    t14 := Add_i64(t11, t13, 'kava: i64 overflow'#10, 1);
    Assign_index(Int64($0000000000000001), t9, t14, 'kava: index out of bounds'#10, 1);
    t15 := g0;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g0 := t17;
  end;
  t18 := Int64($0000000000000000);
  t19 := Index(Int64($0000000000000001), t18, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t19);
  t20 := Int64($0000000000000001);
  t21 := Index(Int64($0000000000000001), t20, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t21);
  t22 := Int64($0000000000000002);
  t23 := Index(Int64($0000000000000001), t22, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t23);
end.
