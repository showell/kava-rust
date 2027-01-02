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
  t41 := Int64($000000000000000A);
  Make_array(0, 8, [t41], 'kava: out of memory'#10, 1);
  t42 := Int64($0000000000000014);
  Make_array(1, 8, [t42], 'kava: out of memory'#10, 1);
  t43 := Int64($000000000000001E);
  Make_array(2, 8, [t43], 'kava: out of memory'#10, 1);
  t44 := Int64($0000000000000000);
  g0 := t44;
  while True do begin
    t0 := g0;
    t1 := Int64($0000000000000002);
    if not (Less_signed(t0, t1)) then Break;
    t2 := g0;
    t3 := Int64($0000000000000000);
    if Equal_integer(t2, t3) then begin
      t4 := Int64($0000000000000000);
      t6 := t4;
    end else begin
      t5 := Int64($0000000000000001);
      t6 := t5;
    end;
    t7 := f0(t6);
    Print_signed_newline(t7);
    t8 := g0;
    t9 := Int64($0000000000000000);
    if Equal_integer(t8, t9) then begin
      t10 := Int64($0000000000000000);
      t12 := t10;
    end else begin
      t11 := Int64($0000000000000001);
      t12 := t11;
    end;
    t13 := g0;
    f1(t12, t13);
    t14 := g0;
    t15 := Int64($0000000000000001);
    t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
    g0 := t16;
  end;
  t17 := Length(Int64($0000000000000000));
  Print_signed_newline(t17);
  t18 := Int64($0000000000000000);
  t19 := f0(t18);
  Print_signed_newline(t19);
  t20 := Length(Int64($0000000000000001));
  Print_signed_newline(t20);
  t21 := Int64($0000000000000001);
  t22 := f0(t21);
  Print_signed_newline(t22);
  t23 := g0;
  t24 := Int64($0000000000000000);
  if Equal_integer(t23, t24) then begin
    t25 := Int64($0000000000000000);
    t31 := t25;
  end else begin
    t26 := g0;
    t27 := Int64($0000000000000001);
    if Equal_integer(t26, t27) then begin
      t28 := Int64($0000000000000001);
      t30 := t28;
    end else begin
      t29 := Int64($0000000000000002);
      t30 := t29;
    end;
    t31 := t30;
  end;
  t32 := f0(t31);
  Print_signed_newline(t32);
  t33 := Int64($0000000000000000);
  t34 := Int64($0000000000000002);
  t35 := Int64($0000000000000001);
  t36 := f2(t33, t34, t35);
  Print_signed_newline(t36);
  t37 := Int64($0000000000000000);
  t38 := Int64($0000000000000002);
  t39 := Int64($0000000000000000);
  t40 := f2(t37, t38, t39);
  Print_signed_newline(t40);
end.
