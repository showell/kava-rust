program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(3);
  Set_string_lit(0, 'before_ensure');
  Set_string_lit(1, 'bad x=');
  Set_string_lit(2, 'after_ensure');
  t0 := Int64($0000000000000000);
  Print_string_newline(t0);
  t1 := Int64($0000000000000001);
  t2 := Int64($C004000000000000);
  t3 := To_string_f64(t2, 'kava: out of memory'#10, 1);
  t4 := Concat_string(t1, t3, 'kava: out of memory'#10, 1);
  Diagnostic_text('kava: ensure failed (line 3, column 1): ');
  Diagnostic_string(t4);
  Diagnostic_text(#10);
  Diagnostic_end(1);
end.
