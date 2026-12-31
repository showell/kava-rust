program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
procedure f0(a0: Int64; l0: Int64); forward;

procedure f0(a0: Int64; l0: Int64);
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
  if Less_equal_signed(t0, t1) then begin
    Clear(a0, 8);
    Leave_call;
    Exit;
  end else begin
  end;
  t2 := a0;
  t3 := l0;
  t4 := Int64($0000000000000001);
  t5 := Subtract_i64(t3, t4, 'kava: i64 overflow'#10, 1);
  f0(t2, t5);
  Leave_call;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($000000000000000A);
  t1 := Int64($0000000000000014);
  t2 := Int64($000000000000001E);
  Make_array(0, 8, [t0, t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  g0 := t3;
  t4 := Length(Int64($0000000000000000));
  g1 := t4;
  while True do begin
    t5 := g0;
    t6 := g1;
    if not (Less_signed(t5, t6)) then Break;
    t7 := g0;
    t8 := Index(Int64($0000000000000000), t7, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t8);
    t9 := Int64($0000000000000000);
    t10 := Int64($0000000000000001);
    f0(t9, t10);
    t11 := g0;
    t12 := Int64($0000000000000001);
    t13 := Add_i64(t11, t12, 'kava: i64 overflow'#10, 1);
    g0 := t13;
  end;
end.
