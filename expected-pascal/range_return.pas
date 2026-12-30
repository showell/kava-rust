program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
function f0(a0: Int64): Int64; forward;
function f1(a0: Int64; l0: Int64): Int64; forward;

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
    Leave_call;
    Result := t5;
    Exit;
    t6 := l0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l0 := t8;
  end;
  t9 := Int64($0000000000000000);
  Leave_call;
  Result := t9;
  Exit;
end;

function f1(a0: Int64; l0: Int64): Int64;
var
  l1: Int64;
  l2: Int64;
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l1 := t0;
  t1 := Length(a0);
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := l1;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    t6 := l0;
    if Equal_integer(t5, t6) then begin
      t7 := l1;
      Leave_call;
      Result := t7;
      Exit;
    end else begin
    end;
    t8 := l1;
    t9 := Int64($0000000000000001);
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    l1 := t10;
  end;
  t11 := Length(a0);
  Leave_call;
  Result := t11;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000006);
  g0 := t0;
  t1 := Int64($0000000000000007);
  g1 := t1;
  t2 := Int64($0000000000000004);
  t3 := Int64($0000000000000005);
  t4 := Int64($0000000000000006);
  Make_array(0, 8, [t2, t3, t4], 'kava: out of memory'#10, 1);
  t5 := Int64($0000000000000000);
  t6 := f0(t5);
  Print_signed_newline(t6);
  t7 := Int64($0000000000000000);
  t8 := Int64($0000000000000006);
  t9 := f1(t7, t8);
  Print_signed_newline(t9);
  t10 := Int64($0000000000000000);
  t11 := Int64($0000000000000007);
  t12 := f1(t10, t11);
  Print_signed_newline(t12);
end.
