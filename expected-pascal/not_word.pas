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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  g0 := t0;
  t2 := Int64($0000000000000002);
  if Greater_equal_signed(t0, t2) then begin
    t3 := Int64($0000000000000002);
    g0 := t3;
  end else begin
  end;
end.
