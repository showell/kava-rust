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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000002);
  if Less_signed(t1, t2) then begin
    t3 := Int64($0000000000000001);
    t4 := Int64($0000000000000000);
    if Greater_signed(t3, t4) then begin
      t5 := Int64($0000000000000001);
      t7 := t5;
    end else begin
      t6 := Int64($0000000000000000);
      t7 := t6;
    end;
    t9 := t7;
  end else begin
    t8 := Int64($0000000000000000);
    t9 := t8;
  end;
  t10 := Int64($0000000000000000);
  if Not_equal_integer(t9, t10) then begin
    t11 := Int64($0000000000000001);
    Print_signed_newline(t11);
  end else begin
  end;
end.
