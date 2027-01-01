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
  t13: Int64;
  t14: Int64;
  t15: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FF0000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($0000000000000005);
    if not (Less_signed(t2, t3)) then Break;
    t4 := g0;
    t5 := Int64($4000000000000000);
    t6 := Divide_f64(t4, t5);
    t7 := Int64($3FF0000000000000);
    t8 := g0;
    t9 := Divide_f64(t7, t8);
    t10 := Add_f64(t6, t9);
    g0 := t10;
    Print_f64_newline(t10);
    t12 := g1;
    t13 := Int64($0000000000000001);
    t14 := Add_i64(t12, t13, 'kava: i64 overflow'#10, 1);
    g1 := t14;
  end;
  t15 := Int64($3FF6A09E667F3BCD);
  Print_f64_newline(t15);
end.
