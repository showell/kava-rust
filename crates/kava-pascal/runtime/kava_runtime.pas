unit kava_runtime;
{$mode objfpc}{$H+}{$Q-}{$R-}

interface

procedure Diagnostic_text(const text: AnsiString);
procedure Diagnostic_signed(value: Int64);
procedure Diagnostic_unsigned(value: Int64);
procedure Diagnostic_f64(value: Int64);
procedure Diagnostic_string(id: Int64);
procedure Diagnostic_end(status: LongInt);
procedure Enter_call(limit: Int64; const text: AnsiString; status: LongInt);
procedure Leave_call;
procedure Enter_slot_call(limit, frame_bytes, max_slot_bytes: Int64; const text: AnsiString; status: LongInt);
procedure Leave_slot_call(frame_bytes: Int64);
procedure Slot_copy(var dst: array of Int64; dst_off: Int64; constref src: array of Int64; src_off, len: Int64);
procedure Slot_zero(var dst: array of Int64; off, len: Int64);
procedure Size_slot_array_table(count: Int64);
procedure Init_slot_array(reference, elem_words, elem_byte_size: Int64);
function Slot_array_length(reference: Int64): Int64;
function Slot_array_get_word(reference, at, word_off: Int64; const text: AnsiString; status: LongInt): Int64;
procedure Slot_array_get(reference, at, src_off: Int64; var dst: array of Int64; dst_off, len: Int64; const text: AnsiString; status: LongInt);
procedure Slot_array_set(reference, at: Int64; constref src: array of Int64; src_off: Int64; const text: AnsiString; status: LongInt);
procedure Slot_array_push(reference: Int64; constref src: array of Int64; src_off: Int64; const text: AnsiString; status: LongInt);
procedure Slot_array_pop(reference: Int64; const text: AnsiString; status: LongInt);
procedure Slot_array_clear(reference: Int64);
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
procedure Print_signed(value: Int64);
procedure Print_signed_newline(value: Int64);
procedure Print_unsigned(value: Int64);
procedure Print_unsigned_newline(value: Int64);
procedure Print_f64(value: Int64);
procedure Print_f64_newline(value: Int64);
procedure Print_string(id: Int64);
procedure Print_string_newline(id: Int64);
procedure Size_array_table(count, budget: Int64);
procedure Size_string_table(count: Int64);
procedure Set_string_lit(idx: Int64; const text: AnsiString);
procedure Size_f64_limbs(count: Int64);
procedure Make_array(reference, elem_size: Int64; const items: array of Int64; const text: AnsiString; status: LongInt);
function Index(reference, at: Int64; const text: AnsiString; status: LongInt): Int64;
procedure Assign_index(reference, at, value: Int64; const text: AnsiString; status: LongInt);
procedure Push(reference, elem_size, value: Int64; const text: AnsiString; status: LongInt);
procedure Pop(reference, elem_size: Int64; const text: AnsiString; status: LongInt);
procedure Clear(reference, elem_size: Int64);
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
function Add_f64(a, b: Int64): Int64;
function Subtract_f64(a, b: Int64): Int64;
function Multiply_f64(a, b: Int64): Int64;
function Divide_f64(a, b: Int64): Int64;
function Negate_f64(a: Int64): Int64;
function Sqrt_f64(a: Int64): Int64;
function To_f64_signed(a: Int64): Int64;
function To_f64_unsigned(a: Int64): Int64;
function Round_to_i64(a: Int64; const text: AnsiString; status: LongInt): Int64;
function Truncate_to_i64(a: Int64; const text: AnsiString; status: LongInt): Int64;
function Round_to_u8(a: Int64; const text: AnsiString; status: LongInt): Int64;
procedure Write_u8(value: Int64);
procedure Write_u32(value: Int64);
procedure Write_f32(value: Int64);
procedure Write_flush;
function Less_f64(a, b: Int64): Boolean;
function Less_equal_f64(a, b: Int64): Boolean;
function Greater_f64(a, b: Int64): Boolean;
function Greater_equal_f64(a, b: Int64): Boolean;
function Equal_f64(a, b: Int64): Boolean;
function Not_equal_f64(a, b: Int64): Boolean;
function Equal_string(a, b: Int64): Boolean;
function Not_equal_string(a, b: Int64): Boolean;
function String_length(id: Int64): Int64;
function Concat_string(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
function To_string_signed(value: Int64; const text: AnsiString; status: LongInt): Int64;
function To_string_unsigned(value: Int64; const text: AnsiString; status: LongInt): Int64;
function To_string_f64(value: Int64; const text: AnsiString; status: LongInt): Int64;

implementation

type
  Int64s = array of Int64;
  Elements = record
    length: Int64;
    items: Int64s;
  end;
  TSlotArray = record
    elem_words: Int64;
    elem_byte_size: Int64;
    length: Int64;
    words: Int64s;
  end;

var
  depth: Int64;
  slot_stack_bytes: Int64;
  arrays: array of Elements;
  slot_arrays: array of TSlotArray;
  strings: array of AnsiString;
  string_count: Int64;
  limbs: array of LongInt;
  growing: Boolean;
  growing_text: AnsiString;
  growing_status: LongInt;
  heap_used: Int64;
  heap_budget: Int64;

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

procedure Enter_slot_call(limit, frame_bytes, max_slot_bytes: Int64; const text: AnsiString; status: LongInt);
begin
  Inc(depth);
  if depth > limit then Trap(text, status);
  if (frame_bytes > max_slot_bytes) or (slot_stack_bytes > max_slot_bytes - frame_bytes) then Trap(text, status);
  Inc(slot_stack_bytes, frame_bytes);
end;

procedure Leave_slot_call(frame_bytes: Int64);
begin
  Dec(depth);
  Dec(slot_stack_bytes, frame_bytes);
end;

procedure Slot_copy(var dst: array of Int64; dst_off: Int64; constref src: array of Int64; src_off, len: Int64);
begin
  if len > 0 then System.Move(src[src_off], dst[dst_off], SizeInt(len) * SizeOf(Int64));
end;

procedure Slot_zero(var dst: array of Int64; off, len: Int64);
begin
  if len > 0 then FillQWord(dst[off], SizeInt(len), 0);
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

procedure Print_signed(value: Int64);
begin
  Write(Output, value);
end;

procedure Print_signed_newline(value: Int64);
begin
  WriteLn(Output, value);
end;

procedure Print_unsigned(value: Int64);
begin
  Write(Output, QWord(value));
end;

procedure Print_unsigned_newline(value: Int64);
begin
  WriteLn(Output, QWord(value));
end;

procedure Size_array_table(count, budget: Int64);
begin
  SetLength(arrays, count);
  SetLength(slot_arrays, 0);
  SetLength(strings, 0);
  string_count := 0;
  slot_stack_bytes := 0;
  heap_used := 0;
  heap_budget := budget;
end;

procedure Charge_heap(bytes: Int64; const text: AnsiString; status: LongInt);
begin
  if (bytes > heap_budget) or (heap_used > heap_budget - bytes) then Trap(text, status);
  Inc(heap_used, bytes);
end;

procedure Size_slot_array_table(count: Int64);
begin
  SetLength(slot_arrays, count);
end;

procedure Init_slot_array(reference, elem_words, elem_byte_size: Int64);
begin
  Dec(heap_used, slot_arrays[reference].length * slot_arrays[reference].elem_byte_size);
  slot_arrays[reference].elem_words := elem_words;
  slot_arrays[reference].elem_byte_size := elem_byte_size;
  slot_arrays[reference].length := 0;
  SetLength(slot_arrays[reference].words, 0);
end;

function Slot_array_length(reference: Int64): Int64;
begin
  Result := slot_arrays[reference].length;
end;

procedure Within_slot(reference, at: Int64; const text: AnsiString; status: LongInt);
begin
  if QWord(at) >= QWord(slot_arrays[reference].length) then Trap(text, status);
end;

function Slot_array_get_word(reference, at, word_off: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Within_slot(reference, at, text, status);
  Result := slot_arrays[reference].words[at * slot_arrays[reference].elem_words + word_off];
end;

procedure Slot_array_get(reference, at, src_off: Int64; var dst: array of Int64; dst_off, len: Int64; const text: AnsiString; status: LongInt);
var
  ew: Int64;
begin
  Within_slot(reference, at, text, status);
  ew := slot_arrays[reference].elem_words;
  if len > 0 then System.Move(slot_arrays[reference].words[at * ew + src_off], dst[dst_off], SizeInt(len) * SizeOf(Int64));
end;

procedure Slot_array_set(reference, at: Int64; constref src: array of Int64; src_off: Int64; const text: AnsiString; status: LongInt);
var
  ew: Int64;
begin
  Within_slot(reference, at, text, status);
  ew := slot_arrays[reference].elem_words;
  if ew > 0 then System.Move(src[src_off], slot_arrays[reference].words[at * ew], SizeInt(ew) * SizeOf(Int64));
end;

procedure Slot_array_push(reference: Int64; constref src: array of Int64; src_off: Int64; const text: AnsiString; status: LongInt);
var
  ew, held_words, cap_elems, new_cap, cur_len: Int64;
begin
  Charge_heap(slot_arrays[reference].elem_byte_size, text, status);
  ew := slot_arrays[reference].elem_words;
  cur_len := slot_arrays[reference].length;
  held_words := System.Length(slot_arrays[reference].words);
  cap_elems := held_words div ew;
  if cur_len = cap_elems then begin
    if cap_elems = 0 then new_cap := 4
    else new_cap := 2 * cap_elems;
    if new_cap > capacity div ew then Trap(text, status);
    Grow(slot_arrays[reference].words, new_cap * ew, text, status);
  end;
  if ew > 0 then System.Move(src[src_off], slot_arrays[reference].words[cur_len * ew], SizeInt(ew) * SizeOf(Int64));
  Inc(slot_arrays[reference].length);
end;

procedure Slot_array_pop(reference: Int64; const text: AnsiString; status: LongInt);
begin
  if slot_arrays[reference].length = 0 then Trap(text, status);
  Dec(slot_arrays[reference].length);
  Dec(heap_used, slot_arrays[reference].elem_byte_size);
end;

procedure Slot_array_clear(reference: Int64);
begin
  Dec(heap_used, slot_arrays[reference].length * slot_arrays[reference].elem_byte_size);
  slot_arrays[reference].length := 0;
end;

procedure Size_string_table(count: Int64);
begin
  SetLength(strings, count);
  string_count := count;
end;

procedure Set_string_lit(idx: Int64; const text: AnsiString);
begin
  strings[idx] := text;
end;

procedure Print_string(id: Int64);
begin
  Write(Output, strings[id]);
end;

procedure Print_string_newline(id: Int64);
begin
  WriteLn(Output, strings[id]);
end;

procedure Diagnostic_string(id: Int64);
begin
  Flush(Output);
  Write(StdErr, strings[id]);
end;

function Equal_string(a, b: Int64): Boolean;
begin
  Result := strings[a] = strings[b];
end;

function Not_equal_string(a, b: Int64): Boolean;
begin
  Result := strings[a] <> strings[b];
end;

function String_length(id: Int64): Int64;
begin
  Result := System.Length(strings[id]);
end;

procedure Size_f64_limbs(count: Int64);
begin
  SetLength(limbs, count);
end;

procedure Make_array(reference, elem_size: Int64; const items: array of Int64; const text: AnsiString; status: LongInt);
var
  k: Int64;
begin
  if System.Length(items) > capacity then Trap(text, status);
  Charge_heap(System.Length(items) * elem_size, text, status);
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

procedure Push(reference, elem_size, value: Int64; const text: AnsiString; status: LongInt);
var
  held: Int64;
begin
  Charge_heap(elem_size, text, status);
  held := System.Length(arrays[reference].items);
  if arrays[reference].length = held then begin
    if held > capacity div 2 then Trap(text, status);
    if held = 0 then Grow(arrays[reference].items, 1, text, status)
    else Grow(arrays[reference].items, 2 * held, text, status);
  end;
  arrays[reference].items[arrays[reference].length] := value;
  Inc(arrays[reference].length);
end;

procedure Pop(reference, elem_size: Int64; const text: AnsiString; status: LongInt);
begin
  if arrays[reference].length = 0 then Trap(text, status);
  Dec(arrays[reference].length);
  Dec(heap_used, elem_size);
end;

procedure Clear(reference, elem_size: Int64);
begin
  Dec(heap_used, arrays[reference].length * elem_size);
  arrays[reference].length := 0;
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

function As_double(bits: Int64): Double;
var
  d: Double absolute bits;
begin
  Result := d;
end;

function As_bits(value: Double): Int64;
var
  b: Int64 absolute value;
begin
  Result := b;
end;

function Add_f64(a, b: Int64): Int64;
begin
  Result := As_bits(As_double(a) + As_double(b));
end;

function Subtract_f64(a, b: Int64): Int64;
begin
  Result := As_bits(As_double(a) - As_double(b));
end;

function Multiply_f64(a, b: Int64): Int64;
begin
  Result := As_bits(As_double(a) * As_double(b));
end;

function Divide_f64(a, b: Int64): Int64;
begin
  Result := As_bits(As_double(a) / As_double(b));
end;

function Negate_f64(a: Int64): Int64;
begin
  Result := a xor Low(Int64);
end;

function Sqrt_f64(a: Int64): Int64;
begin
  Result := As_bits(Sqrt(As_double(a)));
end;

function To_f64_signed(a: Int64): Int64;
var
  d: Double;
begin
  d := a;
  Result := As_bits(d);
end;

function To_f64_unsigned(a: Int64): Int64;
var
  d: Double;
begin
  if a < 0 then begin
    d := (a shr 1) or (a and 1);
    d := d + d;
  end else
    d := a;
  Result := As_bits(d);
end;

function Truncate_to_i64(a: Int64; const text: AnsiString; status: LongInt): Int64;
var
  x: Double;
begin
  x := As_double(a);
  if not ((x >= As_double(Int64($C3E0000000000000))) and (x < As_double(Int64($43E0000000000000)))) then Trap(text, status);
  Result := Trunc(x);
end;

function Round_to_i64(a: Int64; const text: AnsiString; status: LongInt): Int64;
var
  x, below, part, half: Double;
  whole: Int64;
begin
  whole := Truncate_to_i64(a, text, status);
  x := As_double(a);
  below := whole;
  if below > x then begin
    whole := whole - 1;
    below := whole;
  end;
  part := x - below;
  half := As_double(Int64($3FE0000000000000));
  if (part > half) or ((part = half) and ((whole and 1) <> 0)) then whole := whole + 1;
  Result := whole;
end;

function Round_to_u8(a: Int64; const text: AnsiString; status: LongInt): Int64;
var
  x, below, part, half: Double;
  whole: Int64;
begin
  x := As_double(a);
  if not ((x >= -0.5) and (x <= 255.5)) then Trap(text, status);
  whole := Trunc(x);
  below := whole;
  if below > x then begin
    whole := whole - 1;
    below := whole;
  end;
  part := x - below;
  half := As_double(Int64($3FE0000000000000));
  if (part > half) or ((part = half) and ((whole and 1) <> 0)) then whole := whole + 1;
  if (whole < 0) or (whole > 255) then Trap(text, status);
  Result := whole;
end;

procedure Write_u8(value: Int64);
begin
  Write(Chr(Byte(value and $FF)));
end;

procedure Write_u32(value: Int64);
var
  u: DWord;
begin
  u := DWord(value);
  Write(Chr(Byte(u and $FF)), Chr(Byte((u shr 8) and $FF)), Chr(Byte((u shr 16) and $FF)), Chr(Byte((u shr 24) and $FF)));
end;

procedure Write_f32(value: Int64);
var
  s: Single;
  u: DWord absolute s;
begin
  s := As_double(value);
  Write(Chr(Byte(u and $FF)), Chr(Byte((u shr 8) and $FF)), Chr(Byte((u shr 16) and $FF)), Chr(Byte((u shr 24) and $FF)));
end;

procedure Write_flush;
begin
  Flush(Output);
end;

function Less_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) < As_double(b);
end;

function Less_equal_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) <= As_double(b);
end;

function Greater_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) > As_double(b);
end;

function Greater_equal_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) >= As_double(b);
end;

function Equal_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) = As_double(b);
end;

function Not_equal_f64(a, b: Int64): Boolean;
begin
  Result := As_double(a) <> As_double(b);
end;

function F64_text(bits: Int64): AnsiString;
var
  biased, power, used, k, i, factor, carry, v, count, exponent, magnitude: LongInt;
  fraction, mantissa: Int64;
  sign, digits, piece: AnsiString;
  kept: array[0..16] of LongInt;
  up, sticky, overflowed: Boolean;

  function Digit(at: LongInt): LongInt;
  begin
    if at < count then Result := Ord(digits[at + 1]) - Ord('0') else Result := 0;
  end;

begin
  biased := (bits shr 52) and $7FF;
  fraction := bits and $FFFFFFFFFFFFF;
  if bits < 0 then sign := '-' else sign := '';
  if biased = $7FF then begin
    if fraction = 0 then Exit(sign + 'inf') else Exit('nan');
  end;
  if (biased = 0) and (fraction = 0) then Exit(sign + '0.0000000000000000e+00');
  if biased = 0 then begin
    mantissa := fraction;
    power := -1074;
  end else begin
    mantissa := fraction or $10000000000000;
    power := biased - 1075;
  end;
  used := 0;
  while mantissa <> 0 do begin
    limbs[used] := mantissa mod 10000;
    mantissa := mantissa div 10000;
    Inc(used);
  end;
  if power >= 0 then factor := 2 else factor := 5;
  for i := 1 to Abs(power) do begin
    carry := 0;
    for k := 0 to used - 1 do begin
      v := limbs[k] * factor + carry;
      limbs[k] := v mod 10000;
      carry := v div 10000;
    end;
    if carry <> 0 then begin
      limbs[used] := carry;
      Inc(used);
    end;
  end;
  Str(limbs[used - 1], digits);
  for k := used - 2 downto 0 do begin
    Str(limbs[k], piece);
    while System.Length(piece) < 4 do piece := '0' + piece;
    digits := digits + piece;
  end;
  count := System.Length(digits);
  sticky := False;
  for k := 18 to count - 1 do
    if Digit(k) <> 0 then sticky := True;
  up := (count > 17) and ((Digit(17) > 5) or ((Digit(17) = 5) and (sticky or (Digit(16) mod 2 = 1))));
  for k := 0 to 16 do kept[k] := Digit(k);
  overflowed := False;
  if up then begin
    k := 16;
    while (k >= 0) and (kept[k] = 9) do begin
      kept[k] := 0;
      Dec(k);
    end;
    if k < 0 then overflowed := True else kept[k] := kept[k] + 1;
  end;
  if overflowed then kept[0] := 1;
  exponent := count - 1;
  if power < 0 then exponent := exponent + power;
  if overflowed then exponent := exponent + 1;
  magnitude := Abs(exponent);
  Result := sign + Chr(Ord('0') + kept[0]) + '.';
  for k := 1 to 16 do Result := Result + Chr(Ord('0') + kept[k]);
  if exponent < 0 then Result := Result + 'e-' else Result := Result + 'e+';
  if magnitude < 10 then Result := Result + '0';
  Str(magnitude, piece);
  Result := Result + piece;
end;

procedure Print_f64(value: Int64);
begin
  Write(Output, F64_text(value));
end;

procedure Print_f64_newline(value: Int64);
begin
  WriteLn(Output, F64_text(value));
end;

procedure Diagnostic_f64(value: Int64);
begin
  Flush(Output);
  Write(StdErr, F64_text(value));
end;

function Push_heap_string(const s: AnsiString; const text: AnsiString; status: LongInt): Int64;
var
  held: Int64;
begin
  Charge_heap(8 + System.Length(s), text, status);
  held := System.Length(strings);
  if string_count = held then begin
    if held = 0 then SetLength(strings, 16)
    else SetLength(strings, 2 * held);
  end;
  strings[string_count] := s;
  Result := string_count;
  Inc(string_count);
end;

function Concat_string(a, b: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  if System.Length(strings[a]) = 0 then Exit(b);
  if System.Length(strings[b]) = 0 then Exit(a);
  Result := Push_heap_string(strings[a] + strings[b], text, status);
end;

function To_string_signed(value: Int64; const text: AnsiString; status: LongInt): Int64;
var
  s: AnsiString;
begin
  Str(value, s);
  Result := Push_heap_string(s, text, status);
end;

function To_string_unsigned(value: Int64; const text: AnsiString; status: LongInt): Int64;
var
  s: AnsiString;
begin
  Str(QWord(value), s);
  Result := Push_heap_string(s, text, status);
end;

function To_string_f64(value: Int64; const text: AnsiString; status: LongInt): Int64;
begin
  Result := Push_heap_string(F64_text(value), text, status);
end;

initialization
  ErrorProc := @Heap_exhausted;
  SetMXCSR(GetMXCSR or $1F80);
  Set8087CW(Get8087CW or $3F);
end.
