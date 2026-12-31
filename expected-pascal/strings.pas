program kava_program;
{$mode objfpc}{$H+}{$Q-}{$R-}
uses kava_runtime;

var
  g0: Int64;
  g1: Int64;
  g2: Int64;
  g3: Int64;
  g4: Int64;
function f0(l0: Int64; l1: Int64; l2: Int64): Int64; forward;
procedure f1(a0: Int64); forward;

function f0(l0: Int64; l1: Int64; l2: Int64): Int64;
var
  t0: Int64;
  t1: Int64;
  t2: Int64;
  t3: Int64;
  t4: Int64;
begin
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := l0;
  t1 := Int64($0000000000000001);
  if Equal_integer(t0, t1) then begin
    t2 := l1;
    t4 := t2;
  end else begin
    t3 := l2;
    t4 := t3;
  end;
  Leave_call;
  Result := t4;
  Exit;
end;

procedure f1(a0: Int64);
var
  l0: Int64;
  l1: Int64;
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
  Enter_call(1000, 'kava: call stack too deep'#10, 1);
  t0 := Int64($0000000000000000);
  l0 := t0;
  t1 := Length(a0);
  l1 := t1;
  while True do begin
    t2 := l0;
    if not (Less_signed(t2, t1)) then Break;
    t4 := l0;
    t5 := Index(a0, t4, 'kava: index out of bounds'#10, 1);
    Print_string_newline(t5);
    t6 := l0;
    t7 := Int64($0000000000000001);
    t8 := Add_i64(t6, t7, 'kava: i64 overflow'#10, 1);
    l0 := t8;
  end;
  Leave_call;
end;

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
  t9: Int64;
  t10: Int64;
  t11: Int64;
  t12: Int64;
  t13: Int64;
  t14: Int64;
  t15: Int64;
  t16: Int64;
  t17: Int64;
  t18: Int64;
  t19: Int64;
  t20: Int64;
  t21: Int64;
  t22: Int64;
  t23: Int64;
  t24: Int64;
  t25: Int64;
  t26: Int64;
  t27: Int64;
  t28: Int64;
  t29: Int64;
  t30: Int64;
  t31: Int64;
  t32: Int64;
  t33: Int64;
  t34: Int64;
  t35: Int64;
  t36: Int64;
  t37: Int64;
  t38: Int64;
  t39: Int64;
  t40: Int64;
  t41: Int64;
  t42: Int64;
  t43: Int64;
  t44: Int64;
  t45: Int64;
  t46: Int64;
begin
  Size_array_table(1, 67108864);
  Size_f64_limbs(200);
  Size_string_table(13);
  Set_string_lit(0, 'hello');
  Set_string_lit(1, '');
  Set_string_lit(2, 'a'#9'b"c\d');
  Set_string_lit(3, 'caf'#195#169);
  Set_string_lit(4, ' ');
  Set_string_lit(5, 'world');
  Set_string_lit(6, 'x');
  Set_string_lit(7, 'one');
  Set_string_lit(8, 'two');
  Set_string_lit(9, '#6b4226');
  Set_string_lit(10, '#3a7d44');
  Set_string_lit(11, 'hsl(120, 70%, 45%)');
  Set_string_lit(12, 'white');
  t0 := Int64($0000000000000000);
  g0 := t0;
  t1 := Int64($0000000000000001);
  g1 := t1;
  t2 := Int64($0000000000000002);
  g2 := t2;
  t3 := Int64($0000000000000003);
  g3 := t3;
  t4 := Int64($0000000000000000);
  Print_string(t4);
  t5 := Int64($0000000000000004);
  Print_string(t5);
  t6 := Int64($0000000000000005);
  Print_string_newline(t6);
  t7 := Int64($0000000000000001);
  Print_string_newline(t7);
  t8 := Int64($0000000000000002);
  Print_string_newline(t8);
  t9 := Int64($0000000000000003);
  Print_string_newline(t9);
  t10 := Int64($0000000000000000);
  g4 := t10;
  t12 := Int64($0000000000000000);
  if not (Equal_string(t10, t12)) then begin
    Diagnostic_text('kava: expect failed (line 25, column 1): got ');
    Diagnostic_string(t10);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t12);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t14 := Int64($0000000000000005);
  if not (Not_equal_string(t10, t14)) then begin
    Diagnostic_text('kava: expect failed (line 26, column 1): got ');
    Diagnostic_string(t10);
    Diagnostic_text(', expected != ');
    Diagnostic_string(t14);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t15 := Int64($0000000000000001);
  t16 := Int64($0000000000000001);
  if not (Equal_string(t15, t16)) then begin
    Diagnostic_text('kava: expect failed (line 27, column 1): got ');
    Diagnostic_string(t15);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t16);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t17 := Int64($0000000000000001);
  t18 := Int64($0000000000000006);
  if not (Not_equal_string(t17, t18)) then begin
    Diagnostic_text('kava: expect failed (line 28, column 1): got ');
    Diagnostic_string(t17);
    Diagnostic_text(', expected != ');
    Diagnostic_string(t18);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t19 := Int64($0000000000000000);
  t20 := Int64($0000000000000007);
  t21 := Int64($0000000000000008);
  t22 := f0(t19, t20, t21);
  g4 := t22;
  t24 := Int64($0000000000000008);
  if not (Equal_string(t22, t24)) then begin
    Diagnostic_text('kava: expect failed (line 30, column 1): got ');
    Diagnostic_string(t22);
    Diagnostic_text(', expected == ');
    Diagnostic_string(t24);
    Diagnostic_text(#10);
    Diagnostic_end(1);
  end;
  t26 := Int64($0000000000000008);
  if Equal_string(t22, t26) then begin
    t28 := Int64($0000000000000007);
    if Equal_string(t22, t28) then begin
      t29 := Int64($0000000000000000);
      t31 := t29;
    end else begin
      t30 := Int64($0000000000000001);
      t31 := t30;
    end;
    t33 := t31;
  end else begin
    t32 := Int64($0000000000000000);
    t33 := t32;
  end;
  t34 := Int64($0000000000000000);
  if Not_equal_integer(t33, t34) then begin
    Print_string_newline(t22);
  end else begin
  end;
  t36 := Int64($0000000000000009);
  t37 := Int64($000000000000000A);
  Make_array(0, 8, [t36, t37], 'kava: out of memory'#10, 1);
  t38 := Int64($000000000000000B);
  Push(Int64($0000000000000000), 8, t38, 'kava: out of memory'#10, 1);
  t39 := Int64($0000000000000000);
  t40 := Int64($000000000000000C);
  Assign_index(Int64($0000000000000000), t39, t40, 'kava: index out of bounds'#10, 1);
  t41 := Int64($0000000000000000);
  f1(t41);
  t42 := Int64($0000000000000000);
  t43 := Index(Int64($0000000000000000), t42, 'kava: index out of bounds'#10, 1);
  Draw_background(t43);
  t44 := Int64($0000000000000002);
  t45 := Index(Int64($0000000000000000), t44, 'kava: index out of bounds'#10, 1);
  t46 := Int64($4000000000000000);
  Draw_stroke(t45, t46);
end.
