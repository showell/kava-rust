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
  t24: Int64;
  t25: Int64;
  t26: Int64;
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  t1 := Int64($0000000000000014);
  t2 := Int64($000000000000001E);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000001);
  t4 := Int64($0000000000000002);
  t5 := Int64($0000000000000003);
  t6 := Int64($0000000000000004);
  Make_array(1, 8, [t3, t4, t5, t6], 'kava: out of memory'#10, 1);
  t7 := Int64($0000000000000000);
  g0 := t7;
  t8 := Length(Int64($0000000000000000));
  g1 := t8;
  while True do begin
    t9 := g0;
    t10 := g1;
    if not (Less_signed(t9, t10)) then Break;
    t11 := g0;
    t12 := g0;
    t13 := Index(Int64($0000000000000000), t12, 'kava: index out of bounds'#10, 1);
    t14 := g0;
    t15 := Index(Int64($0000000000000001), t14, 'kava: index out of bounds'#10, 1);
    t16 := Add_i64(t13, t15, 'kava: i64 overflow'#10, 1);
    Assign_index(Int64($0000000000000000), t11, t16, 'kava: index out of bounds'#10, 1);
    t17 := g0;
    t18 := g0;
    t19 := Index(Int64($0000000000000000), t18, 'kava: index out of bounds'#10, 1);
    Assign_index(Int64($0000000000000001), t17, t19, 'kava: index out of bounds'#10, 1);
    t20 := g0;
    t21 := Index(Int64($0000000000000001), t20, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t21);
    t22 := g0;
    t23 := Int64($0000000000000001);
    t24 := Add_i64(t22, t23, 'kava: i64 overflow'#10, 1);
    g0 := t24;
  end;
  t25 := Int64($0000000000000003);
  t26 := Index(Int64($0000000000000001), t25, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t26);
end.
