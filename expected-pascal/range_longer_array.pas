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
  t20 := Int64($000000000000000A);
  t21 := Int64($0000000000000014);
  t22 := Int64($000000000000001E);
  Make_array(0, 8, [t20, t21, t22], 'kava: out of memory'#10, 1);
  t23 := Int64($0000000000000001);
  t24 := Int64($0000000000000002);
  t25 := Int64($0000000000000003);
  t26 := Int64($0000000000000004);
  Make_array(1, 8, [t23, t24, t25, t26], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Length(Int64($0000000000000000));
  g1 := t1;
  while True do begin
    t2 := g0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := g0;
    t5 := g0;
    t6 := Index(Int64($0000000000000000), t5, 'kava: index out of bounds'#10, 1);
    t7 := g0;
    t8 := Index(Int64($0000000000000001), t7, 'kava: index out of bounds'#10, 1);
    t9 := Add_i64(t6, t8, 'kava: i64 overflow'#10, 1);
    Assign_index(Int64($0000000000000000), t4, t9, 'kava: index out of bounds'#10, 1);
    t10 := g0;
    t11 := g0;
    t12 := Index(Int64($0000000000000000), t11, 'kava: index out of bounds'#10, 1);
    Assign_index(Int64($0000000000000001), t10, t12, 'kava: index out of bounds'#10, 1);
    t13 := g0;
    t14 := Index(Int64($0000000000000001), t13, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t14);
    t15 := g0;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g0 := t17;
  end;
  t18 := Int64($0000000000000003);
  t19 := Index(Int64($0000000000000001), t18, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t19);
end.
