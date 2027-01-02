program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(l0: Int64; l1: Int64; l2: Int64); forward;
procedure f1(l0: Int64; l1: Int64; l2: Int64); forward;

procedure f0(l0: Int64; l1: Int64; l2: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($4024000000000000);
  t2 := Multiply_f64(t0, t1);
  t3 := Round_to_i64(t2, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t3);
  Leave_call;
end;

procedure f1(l0: Int64; l1: Int64; l2: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($4024000000000000);
  t2 := Multiply_f64(t0, t1);
  t3 := Round_to_i64(t2, 'kava: no i64 for nan, an infinity or a value past i64'#10, 1);
  Print_signed_newline(t3);
  Leave_call;
end;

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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Divide_f64(t0, t1);
  t3 := Int64($4004000000000000);
  t4 := Int64($4004000000000000);
  t5 := Int64($4014000000000000);
  f0(t3, t4, t5);
  t6 := Int64($4012000000000000);
  t7 := Int64($4004000000000000);
  t8 := Int64($4014000000000000);
  f0(t6, t7, t8);
  t9 := Int64($3FF0000000000000);
  t10 := Int64($3FF8000000000000);
  t11 := Int64($3FF0000000000001);
  f1(t9, t10, t11);
  t12 := Int64($0000000000000032);
  Print_signed_newline(t12);
  t13 := Int64($000000000000000F);
  Print_signed_newline(t13);
end.
