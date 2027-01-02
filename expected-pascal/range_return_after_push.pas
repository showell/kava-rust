program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(a0: Int64): Int64; forward;

function f0(a0: Int64): Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Length(a0);
  l1 := t1;
  while True do begin
    t2 := l0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := l0;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t5);
    t6 := l0;
    t7 := Int64($0000000000000000);
    if Equal_integer(t6, t7) then begin
      t16 := Int64($0000000000000007);
      Push(a0, 8, t16, 'kava: out of memory'#10, 1);
      t17 := Int64($0000000000000000);
      t18 := Int64($0000000000000063);
      Assign_index(a0, t17, t18, 'kava: index out of bounds'#10, 1);
      t8 := Int64($0000000000000001);
      t9 := Int64($0000000000000000);
      t10 := Index(a0, t9, 'kava: index out of bounds'#10, 1);
      t11 := Add_i64(t8, t10, 'kava: i64 overflow'#10, 1);
      Leave_call;
      Result := t11;
      Exit;
    end else begin
    end;
    t12 := l0;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    l0 := t14;
  end;
  t15 := Int64($0000000000000000);
  Leave_call;
  Result := t15;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t2 := Int64($0000000000000005);
  Make_array(0, 8, [t2], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := f0(t0);
  Print_signed_newline(t1);
end.
