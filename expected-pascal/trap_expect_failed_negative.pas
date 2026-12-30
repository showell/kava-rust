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
  t4: Int64;
  t5: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000000);
  t2 := Int64($0000000000000001);
  t3 := Subtract_narrow(t1, t2, Int64($FFFFFFFF80000000), Int64($000000007FFFFFFF), 'kava: i32 overflow'#10, 1);
  g1 := t3;
  t4 := g1;
  t5 := Int64($0000000000000000);
  if not (Greater_signed(t4, t5)) then begin
    Diagnostic_text('kava: expect failed (line 3, column 1): got ');
    Diagnostic_signed(t4);
    Diagnostic_text(', expected > ');
    Diagnostic_signed(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end.
