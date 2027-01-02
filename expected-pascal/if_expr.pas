program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(a0: Int64): Int64; forward;
function f1(a0: Int64; a1: Int64; l0: Int64): Int64; forward;
function f2(a0: Int64; a1: Int64): Int64; forward;

function f0(a0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := Index(a0, t0, 'kava: index out of bounds'#10, 1);
  Leave_call;
  Result := t1;
  Exit;
end;

function f1(a0: Int64; a1: Int64; l0: Int64): Int64;
var
  l1: Int64;
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Not_equal_integer(t0, t1) then begin
    t2 := a0;
    t4 := t2;
  end else begin
    t3 := a1;
    t4 := t3;
  end;
  t5 := f0(t4);
  l1 := t5;
  Leave_call;
  Result := t5;
  Exit;
end;

function f2(a0: Int64; a1: Int64): Int64;
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Length(a0);
  Leave_call;
  Result := t0;
  Exit;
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
  t20: Int64;
  t21: Int64;
  t22: Int64;
  t23: Int64;
  t24: Int64;
  t25: Int64;
  t26: Int64;
begin
  Size_array_table(6, 67108864);
  Size_f64_limbs(200);
  Size_string_table(3);
  Set_string_lit(0, 'neg');
  Set_string_lit(1, 'zero');
  Set_string_lit(2, 'pos');
  t23 := Int64($000000000000000A);
  Make_array(0, 8, [t23], 'kava: out of memory'#10, 1);
  t24 := Int64($0000000000000014);
  Make_array(1, 8, [t24], 'kava: out of memory'#10, 1);
  t25 := Int64($3FF0000000000000);
  t26 := Int64($4000000000000000);
  Make_array(2, 8, [t25], 'kava: out of memory'#10, 1);
  Make_array(3, 8, [t26], 'kava: out of memory'#10, 1);
  Make_array(4, 8, [], 'kava: out of memory'#10, 1);
  Make_array(5, 8, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($0000000000000001);
  Print_string_newline(t1);
  t2 := Int64($0000000000000002);
  Print_string_newline(t2);
  t3 := Int64($0000000000000000);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000006);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000008);
  Print_signed_newline(t5);
  t6 := Int64($0000000000000009);
  Print_signed_newline(t6);
  t7 := Int64($FFFFFFFFFFFFFFFC);
  Print_signed_newline(t7);
  t8 := Int64($0000000000000011);
  Print_signed_newline(t8);
  t9 := Int64($0000000000000001);
  case t9 of
    0: WriteLn('false');
    1: WriteLn('true');
  end;
  t10 := Int64($0000000000000000);
  t11 := Int64($0000000000000001);
  t12 := Int64($0000000000000001);
  t13 := f1(t10, t11, t12);
  Print_signed_newline(t13);
  t14 := Int64($0000000000000000);
  t15 := Int64($0000000000000001);
  t16 := Int64($0000000000000000);
  t17 := f1(t14, t15, t16);
  Print_signed_newline(t17);
  t18 := Int64($0000000000000002);
  t19 := Int64($0000000000000003);
  g0 := t18;
  g1 := t19;
  t22 := f2(t18, t19);
  Print_signed_newline(t22);
end.
