program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
function f0(a0: Int64): Int64; forward;
procedure f1(a0: Int64; l0: Int64); forward;
function f2(a0: Int64; a1: Int64; l0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Length(a0);
  t1 := Int64($0000000000000001);
  t2 := Subtract_i64(t0, t1, 'kava: i64 overflow'#10, 1);
  t3 := Index(a0, t2, 'kava: index out of bounds'#10, 1);
  Leave_call;
  Result := t3;
  Exit;
end;

procedure f1(a0: Int64; l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Push(a0, 8, t0, 'kava: out of memory'#10, 1);
  Leave_call;
end;

function f2(a0: Int64; a1: Int64; l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Equal_integer(t0, t1) then begin
    t2 := a0;
    t4 := t2;
  end else begin
    t3 := a1;
    t4 := t3;
  end;
  t5 := f0(t4);
  Leave_call;
  Result := t5;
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
  t42: Int64;
  t43: Int64;
  t44: Int64;
begin
  Size_array_table(3, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000014);
  Make_array(1, 8, [t1], 'kava: out of memory'#10, 1);
  t2 := Int64($000000000000001E);
  Make_array(2, 8, [t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  g0 := t3;
  while True do begin
    t4 := g0;
    t5 := Int64($0000000000000002);
    if not (Less_signed(t4, t5)) then Break;
    t6 := g0;
    t7 := Int64($0000000000000000);
    if Equal_integer(t6, t7) then begin
      t8 := Int64($0000000000000000);
      t10 := t8;
    end else begin
      t9 := Int64($0000000000000001);
      t10 := t9;
    end;
    t11 := f0(t10);
    Print_signed_newline(t11);
    t12 := g0;
    t13 := Int64($0000000000000000);
    if Equal_integer(t12, t13) then begin
      t14 := Int64($0000000000000000);
      t16 := t14;
    end else begin
      t15 := Int64($0000000000000001);
      t16 := t15;
    end;
    t17 := g0;
    f1(t16, t17);
    t18 := g0;
    t19 := Int64($0000000000000001);
    t20 := Add_i64(t18, t19, 'kava: i64 overflow'#10, 1);
    g0 := t20;
  end;
  t21 := Length(Int64($0000000000000000));
  Print_signed_newline(t21);
  t22 := Int64($0000000000000000);
  t23 := f0(t22);
  Print_signed_newline(t23);
  t24 := Length(Int64($0000000000000001));
  Print_signed_newline(t24);
  t25 := Int64($0000000000000001);
  t26 := f0(t25);
  Print_signed_newline(t26);
  t27 := g0;
  t28 := Int64($0000000000000000);
  if Equal_integer(t27, t28) then begin
    t29 := Int64($0000000000000000);
    t35 := t29;
  end else begin
    t30 := g0;
    t31 := Int64($0000000000000001);
    if Equal_integer(t30, t31) then begin
      t32 := Int64($0000000000000001);
      t34 := t32;
    end else begin
      t33 := Int64($0000000000000002);
      t34 := t33;
    end;
    t35 := t34;
  end;
  t36 := f0(t35);
  Print_signed_newline(t36);
  t37 := Int64($0000000000000000);
  t38 := Int64($0000000000000002);
  t39 := Int64($0000000000000001);
  t40 := f2(t37, t38, t39);
  Print_signed_newline(t40);
  t41 := Int64($0000000000000000);
  t42 := Int64($0000000000000002);
  t43 := Int64($0000000000000000);
  t44 := f2(t41, t42, t43);
  Print_signed_newline(t44);
end.
