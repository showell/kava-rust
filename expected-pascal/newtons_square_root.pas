program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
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
  t0 := Int64($0000000000000005);
  g0 := t0;
  t1 := Int64($3FF0000000000000);
  g1 := t1;
  t2 := Int64($0000000000000000);
  g2 := t2;
  while True do begin
    t3 := g2;
    t4 := Int64($0000000000000005);
    if not (Less_signed(t3, t4)) then Break;
    t5 := g1;
    t6 := Int64($4000000000000000);
    t7 := Divide_f64(t5, t6);
    t8 := Int64($3FF0000000000000);
    t9 := g1;
    t10 := Divide_f64(t8, t9);
    t11 := Add_f64(t7, t10);
    g1 := t11;
    t12 := g1;
    Print_f64_newline(t12);
    t13 := g2;
    t14 := Int64($0000000000000001);
    t15 := Add_i64(t13, t14, 'kava: i64 overflow'#10, 1);
    g2 := t15;
  end;
  t16 := Int64($4000000000000000);
  t17 := Sqrt_f64(t16);
  Print_f64_newline(t17);
end.
