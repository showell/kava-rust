program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
procedure f0(a0: Int64; l0: Int64); forward;

procedure f0(a0: Int64; l0: Int64);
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
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  l1 := t0;
  t1 := Length(a0);
  l2 := t1;
  while True do begin
    t2 := l1;
    t3 := l2;
    if not (Less_signed(t2, t3)) then Break;
    t4 := l1;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t5);
    t6 := l1;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l1 := t8;
  end;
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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000002);
  Make_array(0, 8, [t1, t2], 'kava: out of memory'#10, 1);
  t3 := Int64($0000000000000000);
  t4 := Int64($0000000000000000);
  t5 := Int64($0000000000000001);
  t6 := Subtract_i64(t4, t5, 'kava: i64 overflow'#10, 1);
  f0(t3, t6);
end.
