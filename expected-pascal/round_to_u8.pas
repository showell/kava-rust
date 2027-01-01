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
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  Print_unsigned_newline(t0);
  t1 := Int64($0000000000000000);
  Print_unsigned_newline(t1);
  t2 := Int64($0000000000000000);
  Print_unsigned_newline(t2);
  t3 := Int64($0000000000000002);
  Print_unsigned_newline(t3);
  t4 := Int64($0000000000000002);
  Print_unsigned_newline(t4);
  t5 := Int64($00000000000000FE);
  Print_unsigned_newline(t5);
  t6 := Int64($00000000000000FF);
  Print_unsigned_newline(t6);
  t7 := Int64($BFE0000000000000);
  t8 := Int64($8000000000000000);
  t9 := Int64($3FE0000000000000);
  t10 := Int64($3FF8000000000000);
  t11 := Int64($4004000000000000);
  t12 := Int64($406FD00000000000);
  t13 := Int64($406FEFFFFFFFFFFF);
  Make_array(0, 8, [t7, t8, t9, t10, t11, t12, t13], 'kava: out of memory'#10, 1);
  t14 := Int64($0000000000000000);
  g0 := t14;
  t15 := Length(Int64($0000000000000000));
  g1 := t15;
  while True do begin
    t16 := g0;
    if not (Less_signed(t16, t15)) then Break;
    t18 := g0;
    t19 := Index(Int64($0000000000000000), t18, 'kava: index out of bounds'#10, 1);
    t20 := Round_to_u8(t19, 'kava: no u8 for nan, an infinity or a value past u8'#10, 1);
    Print_unsigned_newline(t20);
    t21 := g0;
    t22 := Int64($0000000000000001);
    t23 := Add_i64(t21, t22, 'kava: i64 overflow'#10, 1);
    g0 := t23;
  end;
end.
