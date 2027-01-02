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
  t31 := Int64($0000000000000004);
  t32 := Int64($0000000000000005);
  t33 := Int64($0000000000000006);
  Make_array(0, 8, [t31, t32, t33], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Length(Int64($0000000000000000));
  g3 := t1;
  while True do begin
    t2 := g0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := g0;
    t5 := Index(Int64($0000000000000000), t4, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t5);
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    g0 := t8;
  end;
  t9 := Int64($0000000000000005);
  Print_signed_newline(t9);
  t10 := Int64($0000000000000009);
  Print_signed_newline(t10);
  t11 := Int64($0000000000000000);
  g1 := t11;
  while True do begin
    t12 := g1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    t15 := Int64($0000000000000004);
    if not (Less_signed(t14, t15)) then Break;
    t16 := g1;
    t17 := Int64($0000000000000001);
    t18 := Add_i64(t16, t17, 'kava: i64 overflow'#10, 1);
    g1 := t18;
  end;
  t19 := g1;
  Print_signed_newline(t19);
  t20 := Int64($0000000000000000);
  g2 := t20;
  t21 := Length(Int64($0000000000000000));
  g4 := t21;
  while True do begin
    t22 := g2;
    t23 := g4;
    if not (Less_signed(t22, t23)) then Break;
    t24 := Int64($0000000000000000);
    t25 := f0(t24);
    Print_signed_newline(t25);
    t26 := g2;
    t27 := Index(Int64($0000000000000000), t26, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t27);
    t28 := g2;
    t29 := Int64($0000000000000001);
    t30 := Add_i64(t28, t29, 'kava: i64 overflow'#10, 1);
    g2 := t30;
  end;
end.
