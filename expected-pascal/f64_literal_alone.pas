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
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($4004000000000000);
  g0 := t0;
  t1 := Int64($4004000000000000);
  Print_f64_newline(t1);
  t2 := Int64($4004000000000000);
  t3 := Int64($4004000000000000);
  if not (Equal_f64(t2, t3)) then begin
    Diagnostic_text('kava: expect failed (line 6, column 1): got ');
    Diagnostic_f64(t2);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t3);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t4 := Int64($4004000000000000);
  Print_f64_newline(t4);
end.
