program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  sg0: array[0..63] of Int64;
  sg1: array[0..511] of Int64;
function f0(l0: Int64; l1: Int64): Int64; forward;

function f0(l0: Int64; l1: Int64): Int64;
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
  sl0: array[0..511] of Int64;
begin
  Enter_slot_call(1000, 4096, 4194304, 'kava: call stack too deep'#10, 1);
  Slot_zero(sl0, 0, 512);
  Slot_copy(sl0, 0, sg1, 0, 512);
  Slot_copy(sl0, 0, sg0, 0, 64);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000000);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000000);
  t5 := Int64($0000000000000000);
  t6 := Int64($0000000000000000);
  t7 := Int64($0000000000000000);
  t8 := Int64($0000000000000000);
  t9 := Int64($0000000000000000);
  t10 := Int64($0000000000000000);
  t11 := Int64($0000000000000000);
  t12 := Int64($0000000000000000);
  t13 := Int64($0000000000000000);
  t14 := Int64($0000000000000000);
  t15 := l1;
  sl0[0] := t15;
  sl0[1] := t0;
  sl0[2] := t1;
  sl0[3] := t2;
  sl0[4] := t3;
  sl0[5] := t4;
  sl0[6] := t5;
  sl0[7] := t6;
  sl0[8] := t7;
  sl0[9] := t8;
  sl0[10] := t9;
  sl0[11] := t10;
  sl0[12] := t11;
  sl0[13] := t12;
  sl0[14] := t13;
  sl0[15] := t14;
  t16 := l0;
  t17 := Int64($0000000000000000);
  if Less_equal_signed(t16, t17) then begin
    t18 := sl0[0];
    Leave_slot_call(4096);
    Result := t18;
    Exit;
  end else begin
  end;
  t19 := l0;
  t20 := Int64($0000000000000001);
  t21 := Subtract_i64(t19, t20, 'kava: i64 overflow'#10, 1);
  t22 := sl0[0];
  t23 := Int64($0000000000000001);
  t24 := Add_i64(t22, t23, 'kava: i64 overflow'#10, 1);
  t25 := f0(t21, t24);
  Leave_slot_call(4096);
  Result := t25;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Slot_zero(sg0, 0, 64);
  Slot_zero(sg1, 0, 512);
  t0 := Int64($00000000000000C8);
  t1 := Int64($0000000000000007);
  t2 := f0(t0, t1);
  Print_signed_newline(t2);
  t3 := Int64($00000000000007D0);
  t4 := Int64($0000000000000001);
  t5 := f0(t3, t4);
  Print_signed_newline(t5);
end.
