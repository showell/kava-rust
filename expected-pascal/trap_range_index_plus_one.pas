program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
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
  t0 := Int64($0000000000000001);
  t1 := Int64($0000000000000002);
  Make_array(0, 8, [t0, t1], 'kava: out of memory'#10, 1);
  t2 := Int64($0000000000000000);
  g0 := t2;
  t3 := Length(Int64($0000000000000000));
  g1 := t3;
  while True do begin
    t4 := g0;
    t5 := g1;
    if not (Less_signed(t4, t5)) then Break;
    t6 := g0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    t9 := Index(Int64($0000000000000000), t8, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t9);
    t10 := g0;
    t11 := Int64($0000000000000001);
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    g0 := t12;
  end;
end.
