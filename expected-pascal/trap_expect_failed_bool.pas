program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  t1 := Int64($0000000000000001);
  if not (Equal_integer(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 2, column 1): got ');
    case t0 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(', expected == ');
    case t1 of
      0: Diagnostic_text('false');
      1: Diagnostic_text('true');
    end;
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
