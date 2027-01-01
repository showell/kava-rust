program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(1);
  Set_string_lit(0, 'before expect');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($0000000000000001);
  t2 := Int64($0000000000000000);
  if not (Equal_integer(t1, t2)) then begin
    Diagnostic_text('kava: expect failed (line 5, column 1): got ');
    Diagnostic_signed(t1);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t2);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
