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
  t14 := Int64($3FF0000000000000);
  g0 := t14;
  t15 := Int64($0000000000000000);
  g1 := t15;
  while True do begin
    t0 := g1;
    t1 := Int64($0000000000000005);
    if not (Less_signed(t0, t1)) then Break;
    t2 := g0;
    t3 := Int64($4000000000000000);
    t4 := Divide_f64(t2, t3);
    t5 := Int64($3FF0000000000000);
    t6 := g0;
    t7 := Divide_f64(t5, t6);
    t8 := Add_f64(t4, t7);
    g0 := t8;
    Print_f64_newline(t8);
    t10 := g1;
    t11 := Int64($0000000000000001);
    t12 := Add_i64(t10, t11, 'kava: i64 overflow'#10, 1);
    g1 := t12;
  end;
  t13 := Int64($3FF6A09E667F3BCD);
  Print_f64_newline(t13);
end.
