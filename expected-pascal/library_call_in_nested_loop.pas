program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Less_equal_f64(t0, t1) then begin
    t2 := Int64($0000000000000000);
    t3 := l0;
    t4 := Subtract_f64(t2, t3);
    t6 := t4;
  end else begin
    t5 := l0;
    t6 := t5;
  end;
  Leave_call;
  Result := t6;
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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($0000000000000002);
    if not (Less_signed(t1, t2)) then Break;
    t3 := Int64($0000000000000000);
    g1 := t3;
    t4 := Int64($0000000000000002);
    g2 := t4;
    while True do begin
      t5 := g1;
      t6 := g2;
      if not (Less_signed(t5, t6)) then Break;
      t7 := g0;
      t8 := g1;
      t9 := Subtract_i64(t7, t8, 'kava: i64 overflow'#10, 1);
      t10 := To_f64_signed(t9);
      t11 := f0(t10);
      Print_f64_newline(t11);
      t12 := g1;
      t13 := Int64($0000000000000001);
      t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
      g1 := t14;
    end;
    t15 := g0;
    t16 := Int64($0000000000000001);
    t17 := Add_i64(t15, t16, 'kava: i64 overflow'#10, 1);
    g0 := t17;
  end;
end.
