program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
  t7: Int64;
  t8: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($0000000000000002);
  Print_signed_newline(t0);
  t1 := Int64($0000000000000006);
  Print_signed_newline(t1);
  t2 := Int64($000000000000000D);
  Print_signed_newline(t2);
  t3 := Int64($0000000000000014);
  Print_signed_newline(t3);
  t4 := Int64($0000000000000007);
  Print_signed_newline(t4);
  t5 := Int64($0000000000000014);
  t6 := Int64($0000000000000014);
  if not (Equal_integer(t5, t6)) then begin
    Diagnostic_text('kava: expect failed (line 12, column 1): got ');
    Diagnostic_signed(t5);
    Diagnostic_text(', expected == ');
    Diagnostic_signed(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t7 := Int64($00000000000000C8);
  Print_unsigned_newline(t7);
  t8 := Int64($4008000000000000);
  Print_f64_newline(t8);
end.
