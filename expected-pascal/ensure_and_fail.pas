program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

function f0(l0: Int64): Int64; forward;
function f1(l0: Int64): Int64; forward;

function f0(l0: Int64): Int64;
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
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Greater_equal_f64(t0, t1) then begin
  end else begin
    t2 := Int64($0000000000000000);
    t3 := l0;
    t4 := To_string_f64(t3, 'kava: out of memory'#10, 1);
    t5 := Concat_string(t2, t4, 'kava: out of memory'#10, 1);
    Diagnostic_text('kava: ensure failed (line 2, column 3): ');
    Diagnostic_string(t5);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t6 := l0;
  t7 := Sqrt_f64(t6);
  Leave_call;
  Result := t7;
  Exit;
end;

function f1(l0: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
  t6: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000000);
  if Greater_signed(t0, t1) then begin
    t2 := l0;
    Leave_call;
    Result := t2;
    Exit;
  end else begin
    t3 := Int64($0000000000000001);
    t4 := l0;
    t5 := To_string_signed(t4, 'kava: out of memory'#10, 1);
    t6 := Concat_string(t3, t5, 'kava: out of memory'#10, 1);
    Diagnostic_text('kava: fail (line 10, column 5): ');
    Diagnostic_string(t6);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
end;

var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  Size_string_table(2);
  Set_string_lit(0, 'negative input: ');
  Set_string_lit(1, 'expected positive, got ');
  t0 := Int64($4022000000000000);
  t1 := f0(t0);
  Print_f64_newline(t1);
  t2 := Int64($0000000000000001);
  t3 := f1(t2);
  Print_signed_newline(t3);
end.
