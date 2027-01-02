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
  t11 := Int64($0000000000000001);
  t12 := Int64($0000000000000002);
  Make_array(0, 8, [t11, t12], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Length(Int64($0000000000000000));
  g1 := t1;
  while True do begin
    t2 := g0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := g0;
    t5 := Int64($0000000000000001);
    t6 := Add_i64(t4, t5, 'kava: i64 overflow'#10, 1);
    t7 := Index(Int64($0000000000000000), t6, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t7);
    t8 := g0;
    t9 := Int64($0000000000000001);
    t10 := Add_i64(t8, t9, 'kava: i64 overflow'#10, 1);
    g0 := t10;
  end;
end.
