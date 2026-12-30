program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64): Int64; forward;
function f1(a0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000007);
  Push(a0, 8, t0, 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000063);
  Assign_index(a0, t1, t2, 'kava: index out of bounds'#10, 1);
  t3 := Int64($0000000000000001);
  Leave_call;
  Result := t3;
  Exit;
end;

function f1(a0: Int64): Int64;
var
  l0: Int64;
  l1: Int64;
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
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Length(a0);
  l1 := t1;
  while True do begin
    t2 := l0;
    t3 := l1;
    if not (Less_signed(t2, t3)) then Break;
    t4 := l0;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t5);
    t6 := l0;
    t7 := Int64($0000000000000000);
    if Equal_integer(t6, t7) then begin
      t8 := a0;
      t17 := Int64($0000000000000007);
      Push(a0, 8, t17, 'kava: out of memory'#10, 1);
      t18 := Int64($0000000000000000);
      t19 := Int64($0000000000000063);
      Assign_index(a0, t18, t19, 'kava: index out of bounds'#10, 1);
      t9 := Int64($0000000000000001);
      t10 := Int64($0000000000000000);
      t11 := Index(a0, t10, 'kava: index out of bounds'#10, 1);
      t12 := Add_i64(t9, t11, 'kava: i64 overflow'#10, 1);
      Leave_call;
      Result := t12;
      Exit;
    end else begin
    end;
    t13 := l0;
    t14 := Int64($0000000000000001);
    t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    l0 := t15;
  end;
  t16 := Int64($0000000000000000);
  Leave_call;
  Result := t16;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000005);
  Make_array(0, 8, [t0], 'kava: out of memory'#10, 1);
  t1 := Int64($0000000000000000);
  t2 := f1(t1);
  Print_signed_newline(t2);
end.
