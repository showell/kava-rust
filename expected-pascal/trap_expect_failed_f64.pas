program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($3FC999999999999A);
  Print_f64_newline(t0);
  t1 := Int64($3FD3333333333334);
  t2 := Int64($3FD3333333333333);
  if not (Equal_f64(t1, t2)) then begin
    Diagnostic_text('kava: expect failed (line 6, column 1): got ');
    Diagnostic_f64(t1);
    Diagnostic_text(', expected == ');
    Diagnostic_f64(t2);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t3 := Int64($3FB999999999999A);
  Print_f64_newline(t3);
end.
