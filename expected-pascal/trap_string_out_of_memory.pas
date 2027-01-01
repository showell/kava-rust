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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(1);
  Set_string_lit(0, 'a');
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  g1 := t1;
  while True do begin
    t2 := g1;
    t3 := Int64($000000000000001E);
    if not (Less_signed(t2, t3)) then Break;
    t4 := g0;
    t5 := String_length(t4);
    Print_signed_newline(t5);
    t6 := g0;
    t7 := g0;
    t8 := Concat_string(t6, t7, 'kava: out of memory'#10, 1);
    g0 := t8;
    t9 := g1;
    t10 := Int64($0000000000000001);
    t11 := Add_i64(t9, t10, 'kava: i64 overflow'#10, 1);
    g1 := t11;
  end;
end.
