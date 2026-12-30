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
begin
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000064);
  g0 := t0;
  Make_array(0, 4, [], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [], 'kava: out of memory'#10, 1);
  t1 := Length(Int64($0000000000000000));
  Print_signed_newline(t1);
  t2 := Length(Int64($0000000000000001));
  Print_signed_newline(t2);
  t3 := Int64($0000000000000000);
  g1 := t3;
  while True do begin
    t4 := g1;
    t5 := Int64($0000000000000064);
    if not (Less_unsigned(t4, t5)) then Break;
    t6 := g1;
    Push(Int64($0000000000000000), 4, t6, 'kava: out of memory'#10, 1);
    t7 := g1;
    t8 := Int64($0000000000000001);
    t9 := Add_narrow(t7, t8, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    g1 := t9;
  end;
  t10 := Length(Int64($0000000000000000));
  Print_signed_newline(t10);
  t11 := Int64($0000000000000000);
  t12 := Index(Int64($0000000000000000), t11, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t12);
  t13 := Length(Int64($0000000000000000));
  t14 := Int64($0000000000000001);
  t15 := Subtract_i64(t13, t14, 'kava: i64 overflow'#10, 1);
  t16 := Index(Int64($0000000000000000), t15, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t16);
  t17 := Int64($0000000000000007);
  Push(Int64($0000000000000001), 8, t17, 'kava: out of memory'#10, 1);
  t18 := Int64($0000000000000008);
  Push(Int64($0000000000000001), 8, t18, 'kava: out of memory'#10, 1);
  t19 := Length(Int64($0000000000000001));
  Print_signed_newline(t19);
  t20 := Int64($0000000000000001);
  t21 := Index(Int64($0000000000000001), t20, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t21);
end.
