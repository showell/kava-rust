program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000004);
  t1 := Int64($0000000000000005);
  t2 := Int64($0000000000000006);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  g0 := t3;
  t4 := Length(Int64($0000000000000000));
  g3 := t4;
  while True do begin
    t5 := g0;
    if not (Less_signed(t5, t4)) then Break;
    t7 := g0;
    t8 := Index(Int64($0000000000000000), t7, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t8);
    t9 := g0;
    t10 := Int64($0000000000000001);
    t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    g0 := t11;
  end;
  t12 := Int64($0000000000000005);
  Print_signed_newline(t12);
  t13 := Int64($0000000000000009);
  Print_signed_newline(t13);
  t14 := Int64($0000000000000000);
  g1 := t14;
  while True do begin
    t15 := g1;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    t18 := Int64($0000000000000004);
    if not (Less_signed(t17, t18)) then Break;
    t19 := g1;
    t20 := Int64($0000000000000001);
    t21 := Add_i64(t19, t20, 'kava: i64 overflow'#10, 1);
    g1 := t21;
  end;
  t22 := g1;
  Print_signed_newline(t22);
  t23 := Int64($0000000000000000);
  g2 := t23;
  t24 := Length(Int64($0000000000000000));
  g4 := t24;
  while True do begin
    t25 := g2;
    t26 := g4;
    if not (Less_signed(t25, t26)) then Break;
    t27 := Int64($0000000000000000);
    t28 := f0(t27);
    Print_signed_newline(t28);
    t29 := g2;
    t30 := Index(Int64($0000000000000000), t29, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t30);
    t31 := g2;
    t32 := Int64($0000000000000001);
    t33 := Add_i64(t31, t32, 'kava: i64 overflow'#10, 1);
    g2 := t33;
  end;
end.
