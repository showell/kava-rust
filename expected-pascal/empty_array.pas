program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 4, [], 'kava: out of memory'#10, 1);
  Make_array(1, 8, [], 'kava: out of memory'#10, 1);
  t0 := Length(Int64($0000000000000000));
  Print_signed_newline(t0);
  t1 := Length(Int64($0000000000000001));
  Print_signed_newline(t1);
  t2 := Int64($0000000000000000);
  g0 := t2;
  while True do begin
    t3 := g0;
    t4 := Int64($0000000000000064);
    if not (Less_unsigned(t3, t4)) then Break;
    t5 := g0;
    Push(Int64($0000000000000000), 4, t5, 'kava: out of memory'#10, 1);
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_narrow(t6, t7, Int64($0000000000000000), Int64($00000000FFFFFFFF), 'kava: u32 overflow'#10, 1);
    g0 := t8;
  end;
  t9 := Length(Int64($0000000000000000));
  Print_signed_newline(t9);
  t10 := Int64($0000000000000000);
  t11 := Index(Int64($0000000000000000), t10, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t11);
  t12 := Length(Int64($0000000000000000));
  t13 := Int64($0000000000000001);
  t14 := Subtract_i64(t12, t13, 'kava: i64 overflow'#10, 1);
  t15 := Index(Int64($0000000000000000), t14, 'kava: index out of bounds'#10, 1);
  Print_unsigned_newline(t15);
  t16 := Int64($0000000000000007);
  Push(Int64($0000000000000001), 8, t16, 'kava: out of memory'#10, 1);
  t17 := Int64($0000000000000008);
  Push(Int64($0000000000000001), 8, t17, 'kava: out of memory'#10, 1);
  t18 := Length(Int64($0000000000000001));
  Print_signed_newline(t18);
  t19 := Int64($0000000000000001);
  t20 := Index(Int64($0000000000000001), t19, 'kava: index out of bounds'#10, 1);
  Print_signed_newline(t20);
end.
