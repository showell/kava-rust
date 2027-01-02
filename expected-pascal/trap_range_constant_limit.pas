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
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  t8 := Int64($0000000000000001);
  t9 := Int64($0000000000000002);
  t10 := Int64($0000000000000003);
  Make_array(0, 8, [t8, t9, t10], 'kava: out of memory'#10, 1);
  t0 := Int64($0000000000000000);
  g0 := t0;
  while True do begin
    t1 := g0;
    t2 := Int64($0000000000000005);
    if not (Less_signed(t1, t2)) then Break;
    t3 := g0;
    t4 := Index(Int64($0000000000000000), t3, 'kava: index out of bounds'#10, 1);
    Print_signed_newline(t4);
    t5 := g0;
    t6 := Int64($0000000000000001);
    t7 := Add_i64(t5, t6, 'kava: i64 overflow'#10, 1);
    g0 := t7;
  end;
end.
