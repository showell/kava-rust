program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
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
  Size_array_table(2, 67108864);
  Size_f64_limbs(200);
  Make_array(0, 8, [], 'kava: out of memory'#10, 1);
  Make_array(1, 4, [], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($00000000007FFFFF);
    if not (Less_signed(t1, t2)) then Break;
    t3 := g0;
    Push(Int64($0000000000000000), 8, t3, 'kava: out of memory'#10, 1);
    t4 := g0;
    t5 := Int64($0000000000000001);
    t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    g0 := t6;
  end;
  t7 := Length(Int64($0000000000000000));
  Print_signed_newline(t7);
  t8 := Int64($0000000000000007);
  Push(Int64($0000000000000001), 4, t8, 'kava: out of memory'#10, 1);
  t9 := Int64($0000000000000007);
  Push(Int64($0000000000000001), 4, t9, 'kava: out of memory'#10, 1);
  t10 := Length(Int64($0000000000000001));
  Print_signed_newline(t10);
  t11 := Int64($0000000000000007);
  Push(Int64($0000000000000001), 4, t11, 'kava: out of memory'#10, 1);
  t12 := Length(Int64($0000000000000001));
  Print_signed_newline(t12);
end.
