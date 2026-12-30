program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
  g5: Int64;
  g6: Int64;
function f0(a0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000007);
  Push(a0, 8, t0, 'kava: out of memory'#10, 1);
  t1 := Length(a0);
  Leave_call;
  Result := t1;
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
  t27: Int64;
  t28: Int64;
  t29: Int64;
  t30: Int64;
  t31: Int64;
  t32: Int64;
  t33: Int64;
  t34: Int64;
  t35: Int64;
  t36: Int64;
  t37: Int64;
  t38: Int64;
  t39: Int64;
  t40: Int64;
  t41: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000004);
  t1 := Int64($0000000000000005);
  t2 := Int64($0000000000000006);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000009);
  g0 := t3;
  t4 := Int64($0000000000000004);
  g1 := t4;
  t5 := Int64($0000000000000000);
  g2 := t5;
  t6 := Length(Int64($0000000000000000));
  g3 := t6;
  while True do begin
    t7 := g2;
    t8 := g3;
    if not (Less_signed(t7, t8)) then Break;
    t9 := g2;
    t10 := Index(Int64($0000000000000000), t9, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t10);
    t11 := g2;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    g2 := t13;
  end;
  t14 := g0;
  t15 := g1;
  t16 := Subtract_i64(t14, t15, 'kava: i64 overflow'#10, 1);
  Print_signed_newline(t16);
  t17 := g0;
  t18 := g1;
  t19 := Subtract_i64(t17, t18, 'kava: i64 overflow'#10, 1);
  t20 := g1;
  if Greater_signed(t19, t20) then begin
    t21 := g0;
    Print_signed_newline(t21);
  end else begin
  end;
  t22 := Int64($0000000000000000);
  g4 := t22;
  while True do begin
    t23 := g4;
    t24 := Int64($0000000000000001);
    t25 := Add_i64(t23, t24, 'kava: i64 overflow'#10, 1);
    t26 := g1;
    if not (Less_signed(t25, t26)) then Break;
    t27 := g4;
    t28 := Int64($0000000000000001);
    t29 := Add_i64(t27, t28, 'kava: i64 overflow'#10, 1);
    g4 := t29;
  end;
  t30 := g4;
  Print_signed_newline(t30);
  t31 := Int64($0000000000000000);
  g5 := t31;
  t32 := Length(Int64($0000000000000000));
  g6 := t32;
  while True do begin
    t33 := g5;
    t34 := g6;
    if not (Less_signed(t33, t34)) then Break;
    t35 := Int64($0000000000000000);
    t36 := f0(t35);
    Print_signed_newline(t36);
    t37 := g5;
    t38 := Index(Int64($0000000000000000), t37, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t38);
    t39 := g5;
    t40 := Int64($0000000000000001);
    t41 := Add_i64(t39, t40, 'kava: i64 overflow'#10, 1);
    g5 := t41;
  end;
end.
