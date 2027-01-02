program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Length(a0);
  l1 := t1;
  while True do begin
    t2 := Int64($0000000000000000);
    if not (Less_signed(t2, t1)) then Break;
    t4 := Int64($0000000000000000);
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    Leave_call;
    Result := t5;
    Exit;
  end;
  t6 := Int64($0000000000000000);
  Leave_call;
  Result := t6;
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
    if not (Less_signed(t2, t1)) then Break;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t8 := Int64($0000000000000004);
  t9 := Int64($0000000000000005);
  t10 := Int64($0000000000000006);
  Make_array(0, 8, [t8, t9, t10], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  t1 := f0(t0);
  Print_signed_newline(t1);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000006);
  t4 := f1(t2, t3);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000000);
  t6 := Int64($0000000000000007);
  t7 := f1(t5, t6);
  Print_signed_newline(t7);
end.
