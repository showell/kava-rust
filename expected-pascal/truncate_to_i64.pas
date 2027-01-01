program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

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
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t7 := Int64($400599999999999A);
  t8 := Truncate_to_i64(t7, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t8);
  t9 := Int64($C00599999999999A);
  t10 := Truncate_to_i64(t9, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t10);
  t11 := Int64($3FE0000000000000);
  t12 := Truncate_to_i64(t11, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t12);
  t13 := Int64($BFE0000000000000);
  t14 := Truncate_to_i64(t13, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t14);
  t15 := Int64($8000000000000000);
  t16 := Truncate_to_i64(t15, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t16);
  t17 := Int64($43DFFFFFFFFFFFFF);
  t18 := Truncate_to_i64(t17, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t18);
  t19 := Int64($C3E0000000000000);
  t20 := Truncate_to_i64(t19, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t20);
end.
