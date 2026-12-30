unit kava_runtime;
{$mode objfpc}{$H+}{$Q-}{$R-}

interface

procedure Diagnostic_text(const text: AnsiString);
procedure Diagnostic_signed(value: Int64);
procedure Diagnostic_unsigned(value: Int64);
procedure Diagnostic_end(status: LongInt);
procedure Enter_call(limit: Int64; const text: AnsiString; status: LongInt);
procedure Leave_call;
function Add_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
function Add_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Add_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Subtract_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
function Subtract_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Subtract_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Multiply_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
function Multiply_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Multiply_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function Divide_signed(a, b, least: Int64; const overflow_text: AnsiString; overflow_status: LongInt; const zero_text: AnsiString; zero_status: LongInt): Int64;
function Divide_unsigned(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
function Remainder_signed(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
function Remainder_unsigned(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
procedure Print_signed_newline(value: Int64);
procedure Print_unsigned_newline(value: Int64);
procedure Size_array_table(count: Int64);
procedure Make_array(reference: Int64; const items: array of Int64; const text: AnsiString; status: LongInt);
function Index(reference, at: Int64; const text: AnsiString; status: LongInt): Int64;
procedure Assign_index(reference, at, value: Int64; const text: AnsiString; status: LongInt);
procedure Push(reference, value: Int64; const text: AnsiString; status: LongInt);
function Length(reference: Int64): Int64;
function Less_signed(a, b: Int64): Boolean;
function Less_equal_signed(a, b: Int64): Boolean;
function Greater_signed(a, b: Int64): Boolean;
function Greater_equal_signed(a, b: Int64): Boolean;
function Equal_integer(a, b: Int64): Boolean;
function Not_equal_integer(a, b: Int64): Boolean;
function Less_unsigned(a, b: Int64): Boolean;
function Less_equal_unsigned(a, b: Int64): Boolean;
function Greater_unsigned(a, b: Int64): Boolean;
function Greater_equal_unsigned(a, b: Int64): Boolean;

implementation

type
  Int64s = array of Int64;
  Elements = record
    length: Int64;
    items: Int64s;
  end;

var
  depth: Int64;
  arrays: array of Elements;
  growing: Boolean;
  growing_text: AnsiString;
  growing_status: LongInt;

const
  capacity = High(SizeInt) div (2 * SizeOf(Int64));

procedure Diagnostic_text(const text: AnsiString);
begin
  Flush(Output);
  Write(StdErr, text);
end;

procedure Diagnostic_signed(value: Int64);
begin
  Flush(Output);
  Write(StdErr, value);
end;

procedure Diagnostic_unsigned(value: Int64);
begin
  Flush(Output);
  Write(StdErr, QWord(value));
end;

procedure Diagnostic_end(status: LongInt);
begin
  Flush(Output);
  Flush(StdErr);
  Halt(status);
end;

procedure Trap(const text: AnsiString; status: LongInt);
begin
  Diagnostic_text(text);
  Diagnostic_end(status);
end;

procedure Grow(var items: Int64s; count: Int64; const text: AnsiString; status: LongInt);
begin
  growing_text := text;
  growing_status := status;
  growing := True;
  SetLength(items, count);
  growing := False;
end;

procedure Heap_exhausted(number: LongInt; address: CodePointer; frame: Pointer);
begin
  if growing and (number = 203) then Trap(growing_text, growing_status);
end;

procedure Enter_call(limit: Int64; const text: AnsiString; status: LongInt);
begin
  Inc(depth);
  if depth > limit then Trap(text, status);
end;

procedure Leave_call;
begin
  Dec(depth);
end;

function Narrow(value, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  if (value < least) or (value > largest) then Trap(text, status);
  Result := value;
end;

function Add_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := Narrow(a + b, least, largest, text, status);
end;

function Add_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := a + b;
  if ((a xor Result) and (b xor Result)) < 0 then Trap(text, status);
end;

function Add_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := a + b;
  if QWord(Result) < QWord(a) then Trap(text, status);
end;

function Subtract_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := Narrow(a - b, least, largest, text, status);
end;

function Subtract_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := a - b;
  if ((a xor b) and (a xor Result)) < 0 then Trap(text, status);
end;

function Subtract_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  if QWord(a) < QWord(b) then Trap(text, status);
  Result := a - b;
end;

function Multiply_narrow(a, b, least, largest: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := Narrow(a * b, least, largest, text, status);
end;

function Multiply_i64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
var
  wrapped: Boolean;
begin
  Result := a * b;
  if b = -1 then wrapped := a = Low(Int64)
  else if b = 0 then wrapped := False
  else wrapped := (Result div b) <> a;
  if wrapped then Trap(text, status);
end;

function Multiply_u64(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := Int64(QWord(a) * QWord(b));
  if (b <> 0) and ((QWord(Result) div QWord(b)) <> QWord(a)) then Trap(text, status);
end;

function Divide_signed(a, b, least: Int64; const overflow_text: AnsiString; overflow_status: LongInt; const zero_text: AnsiString; zero_status: LongInt): Int64;
begin
  if b = 0 then Trap(zero_text, zero_status);
  if b = -1 then begin
    if a = least then Trap(overflow_text, overflow_status);
    Result := -a;
  end else
    Result := a div b;
end;

function Divide_unsigned(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
begin
  if b = 0 then Trap(zero_text, zero_status);
  Result := Int64(QWord(a) div QWord(b));
end;

function Remainder_signed(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
begin
  if b = 0 then Trap(zero_text, zero_status);
  if b = -1 then Result := 0
  else Result := a mod b;
end;

function Remainder_unsigned(a, b: Int64; const zero_text: AnsiString; zero_status: LongInt): Int64;
begin
  if b = 0 then Trap(zero_text, zero_status);
  Result := Int64(QWord(a) mod QWord(b));
end;

procedure Print_signed_newline(value: Int64);
begin
  WriteLn(Output, value);
end;

procedure Print_unsigned_newline(value: Int64);
begin
  WriteLn(Output, QWord(value));
end;

procedure Size_array_table(count: Int64);
begin
  SetLength(arrays, count);
end;

procedure Make_array(reference: Int64; const items: array of Int64; const text: AnsiString; status: LongInt);
var
  k: Int64;
begin
  if System.Length(items) > capacity then Trap(text, status);
  arrays[reference].length := System.Length(items);
  Grow(arrays[reference].items, System.Length(items), text, status);
  for k := 0 to System.Length(items) - 1 do arrays[reference].items[k] := items[k];
end;

procedure Within(reference, at: Int64; const text: AnsiString; status: LongInt);
begin
  if QWord(at) >= QWord(arrays[reference].length) then Trap(text, status);
end;

function Index(reference, at: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Within(reference, at, text, status);
  Result := arrays[reference].items[at];
end;

procedure Assign_index(reference, at, value: Int64; const text: AnsiString; status: LongInt);
begin
  Within(reference, at, text, status);
  arrays[reference].items[at] := value;
end;

procedure Push(reference, value: Int64; const text: AnsiString; status: LongInt);
var
  held: Int64;
begin
  held := System.Length(arrays[reference].items);
  if arrays[reference].length = held then begin
    if held > capacity div 2 then Trap(text, status);
    if held = 0 then Grow(arrays[reference].items, 1, text, status)
    else Grow(arrays[reference].items, 2 * held, text, status);
  end;
  arrays[reference].items[arrays[reference].length] := value;
  Inc(arrays[reference].length);
end;

function Length(reference: Int64): Int64;
begin
  Result := arrays[reference].length;
end;

function Less_signed(a, b: Int64): Boolean;
begin
  Result := a < b;
end;

function Less_equal_signed(a, b: Int64): Boolean;
begin
  Result := a <= b;
end;

function Greater_signed(a, b: Int64): Boolean;
begin
  Result := a > b;
end;

function Greater_equal_signed(a, b: Int64): Boolean;
begin
  Result := a >= b;
end;

function Equal_integer(a, b: Int64): Boolean;
begin
  Result := a = b;
end;

function Not_equal_integer(a, b: Int64): Boolean;
begin
  Result := a <> b;
end;

function Less_unsigned(a, b: Int64): Boolean;
begin
  Result := QWord(a) < QWord(b);
end;

function Less_equal_unsigned(a, b: Int64): Boolean;
begin
  Result := QWord(a) <= QWord(b);
end;

function Greater_unsigned(a, b: Int64): Boolean;
begin
  Result := QWord(a) > QWord(b);
end;

function Greater_equal_unsigned(a, b: Int64): Boolean;
begin
  Result := QWord(a) >= QWord(b);
end;

initialization
  ErrorProc := @Heap_exhausted;
end.
