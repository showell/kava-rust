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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($FFFFFFFFFFFFFFFF);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  t2 := Int64($FFFFFFFFFFFFFFFF);
  t3 := Int64($0000000000000001);
  if not (Less_unsigned(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 3, column 1): got ');
    Diagnostic_unsigned(t2);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
