program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

procedure f0(l0: Int64); forward;
procedure f1(l0: Int64); forward;
procedure f2(l0: Int64); forward;
procedure f3(l0: Int64); forward;

procedure f0(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  Print_signed_newline(t0);
  Leave_call;
end;

procedure f1(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  f0(t0);
  Leave_call;
end;

procedure f2(l0: Int64);
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
  t5: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000002);
  if Less_signed(t0, t1) then begin
    t2 := l0;
    f1(t2);
  end else begin
    t3 := l0;
    t4 := Int64($0000000000000001);
    t5 := Subtract_i64(t3, t4, 'kava: i64 overflow'#10, 1);
    f2(t5);
  end;
  Leave_call;
end;

procedure f3(l0: Int64);
var
  t0: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  f2(t0);
  Leave_call;
end;

var
  t0: Int64;
begin
  Size_array_table(0, 67108864);
  Size_f64_limbs(200);
  t0 := Int64($00000000000003E6);
  f3(t0);
end.
