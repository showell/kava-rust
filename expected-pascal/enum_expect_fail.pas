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
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000001);
  if not (Equal_integer(t1, t2)) then begin
    Diagnostic_text('kava: expect failed (line 7, column 1): got ');
    case t1 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(', expected == ');
    case t2 of
      0: Diagnostic_text('Light.Red');
      1: Diagnostic_text('Light.Green');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
