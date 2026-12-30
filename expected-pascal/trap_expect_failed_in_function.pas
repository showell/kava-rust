program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if not (Less_unsigned(t0, t1)) then begin
    Diagnostic_text('kava: expect failed (line 2, column 3): got ');
    Diagnostic_unsigned(t0);
    Diagnostic_text(', expected < ');
    Diagnostic_unsigned(t1);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t2 := l0;
  Leave_call;
  Result := t2;
  Exit;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000001);
  t1 := f0(t0);
  Print_unsigned_newline(t1);
  t2 := Int64($0000000000000005);
  t3 := f0(t2);
  Print_unsigned_newline(t3);
end.
