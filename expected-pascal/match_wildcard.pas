program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64); forward;

procedure f0(l0: Int64; l1: Int64; l2: Int64; l3: Int64);
var
  l4: Int64;
  l5: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := l1;
  t2 := l2;
  t9 := Int64($0000000000000000);
  if Equal_integer(t0, t9) then begin
    t3 := Int64($0000000000000000);
    Print_string_newline(t3);
  end else begin
    t8 := Int64($0000000000000001);
    if Equal_integer(t0, t8) then begin
      t4 := Int64($0000000000000000);
      Print_string_newline(t4);
    end else begin
      t7 := Int64($0000000000000002);
      if Equal_integer(t0, t7) then begin
        l5 := t2;
        Print_signed_newline(t2);
      end else begin
        l4 := t1;
        Print_string_newline(t1);
      end;
    end;
  end;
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
  t14: Int64;
  t15: Int64;
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(3);
  Set_string_lit(0, 'other');
  Set_string_lit(1, 'hi');
  Set_string_lit(2, 'ok');
  t0 := Int64($FFFFFFFFFFFFFFFF);
  Print_signed_newline(t0);
  t1 := Int64($000000000000000A);
  Print_signed_newline(t1);
  t2 := Int64($0000000000000009);
  Print_signed_newline(t2);
  t3 := Int64($FFFFFFFFFFFFFFFF);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000003);
  t5 := Int64($0000000000000002);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000000);
  f0(t4, t5, t6, t7);
  t8 := Int64($0000000000000002);
  t9 := Int64($0000000000000007);
  t10 := Int64($000000000000000B);
  t11 := Int64($0000000000000000);
  f0(t8, t11, t9, t10);
  t12 := Int64($0000000000000000);
  t13 := Int64($0000000000000000);
  t14 := Int64($0000000000000000);
  t15 := Int64($0000000000000000);
  f0(t12, t13, t14, t15);
  t16 := Int64($0000000000000001);
  t17 := Int64($0000000000000002);
  t18 := Int64($0000000000000000);
  t19 := Int64($0000000000000000);
  f0(t16, t18, t17, t19);
end.
