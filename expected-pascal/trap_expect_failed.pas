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
  t6: Int64;
  t7: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000004);
  g0 := t0;
  t1 := Int64($0000000000000005);
  g1 := t1;
  t2 := Int64($0000000000000004);
  Print_signed_newline(t2);
  t3 := Int64($0000000000000004);
  t4 := Int64($0000000000000005);
  t5 := Add_i64(t3, t4, 'kava: i64 overflow'#10, 1);
  t6 := Int64($000000000000000A);
  if not (Equal_integer(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 5, column 1): got ');
    Diagnostic_signed(t5);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t7 := Int64($0000000000000005);
  Print_signed_newline(t7);
end.
