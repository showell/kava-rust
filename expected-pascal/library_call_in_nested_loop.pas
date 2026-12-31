program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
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
  t18: Int64;
  t19: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000002);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  t2 := Int64($0000000000000002);
  g3 := t2;
  while True do begin
    t3 := g1;
    t4 := g3;
    if not (Less_signed(t3, t4)) then Break;
    t5 := Int64($0000000000000000);
    g2 := t5;
    t6 := Int64($0000000000000002);
    g4 := t6;
    while True do begin
      t7 := g2;
      t8 := g4;
      if not (Less_signed(t7, t8)) then Break;
      t9 := g1;
      t10 := g2;
      t11 := Subtract_i64(t9, t10, 'kava: i64 overflow'#10, 1);
      t12 := To_f64_signed(t11);
      t13 := f0(t12);
      Print_f64_newline(t13);
      t14 := g2;
      t15 := Int64($0000000000000001);
      t16 := Add_i64(t14, t15, 'kava: i64 overflow'#10, 1);
      g2 := t16;
    end;
    t17 := g1;
    t18 := Int64($0000000000000001);
    t19 := Add_i64(t17, t18, 'kava: i64 overflow'#10, 1);
    g1 := t19;
  end;
end.
