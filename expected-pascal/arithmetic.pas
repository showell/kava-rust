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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000011);
  g0 := t0;
  t1 := Int64($0000000000000005);
  g1 := t1;
  t2 := Int64($0000000000000011);
  t3 := Int64($0000000000000005);
  t4 := Add_i64(t2, t3, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000011);
  t6 := Int64($0000000000000005);
  t7 := Subtract_i64(t5, t6, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t7);
  t8 := Int64($0000000000000011);
  t9 := Int64($0000000000000005);
  t10 := Multiply_i64(t8, t9, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t10);
  t11 := Int64($0000000000000011);
  t12 := Int64($0000000000000005);
  t13 := Divide_signed(t11, t12, Int64($8000000000000000), 'kava: i64 overflow'#10, 1, 'kava: division by zero'#10, 1);
  Print_signed_newline(t13);
  t14 := Int64($0000000000000011);
  t15 := Int64($0000000000000005);
  t16 := Remainder_signed(t14, t15, 'kava: division by zero'#10, 1);
  Print_signed_newline(t16);
  t17 := Int64($0000000000000005);
  t18 := Int64($0000000000000011);
  t19 := Subtract_i64(t17, t18, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t19);
end.
