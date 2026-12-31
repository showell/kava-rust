program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'hello');
  Set_string_lit(1, 'world');
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000001);
  if not (Equal_string(t1, t2)) then begin
    Diagnostic_text('kava: expect failed (line 2, column 1): got ');
    Diagnostic_string(t1);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t2);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
