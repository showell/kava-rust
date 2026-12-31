# fibonacci_bignum.roc: kava-rust's fair Roc twin of
# kava-programs/fibonacci_bignum.kava (base-10^7 U32 limbs, same 0..common +
# common..addend_len addition loops). Uses List.with_capacity + append so LLVM
# hoists Roc's per-element RC/slice uniqueness check (2x faster than List.set).
# N is read from argv so Roc does not evaluate fib(N) at compile time.

base : U32
base = 10000000

limb : List(U32), U64 -> U32
limb = |limbs, place|
	match limbs.get(place) {
		Ok(value) => value
		Err(_) => 0
	}

add_into : List(U32), List(U32) -> List(U32)
add_into = |total_limbs, addend_limbs| {
	common = total_limbs.len()
	addend_len = addend_limbs.len()
	var $out = List.with_capacity(addend_len + 1)
	var $carry = 0
	var $place = 0
	while $place < common {
		a = match total_limbs.get($place) {
			Ok(v) => v
			Err(_) => crash "oob"
		}
		b = match addend_limbs.get($place) {
			Ok(v) => v
			Err(_) => crash "oob"
		}
		limb_sum = a + b + $carry
		$carry = if limb_sum >= base { 1 } else { 0 }
		$out = $out.append(limb_sum - $carry * base)
		$place = $place + 1
	}
	while $place < addend_len {
		b = match addend_limbs.get($place) {
			Ok(v) => v
			Err(_) => crash "oob"
		}
		limb_sum = b + $carry
		$carry = if limb_sum >= base { 1 } else { 0 }
		$out = $out.append(limb_sum - $carry * base)
		$place = $place + 1
	}
	if $carry > 0 {
		$out = $out.append($carry)
	}
	$out
}

digits_of : List(U32) -> List(U8)
digits_of = |limbs| {
	top = limbs.len() - 1
	var $out = limb(limbs, top).to_str().to_utf8()
	var $place = top
	while $place > 0 {
		$place = $place - 1
		lower = limb(limbs, $place)
		var $power = 1000000
		while $power > 0 {
			$out = $out.append(48 + ((lower // $power) % 10).to_u8_wrap())
			$power = $power // 10
		}
	}
	$out
}

fib : U64 -> List(U32)
fib = |count| {
	var $smaller = [0]
	var $larger = [1]
	var $m = 1
	while $m < count {
		sum = add_into($smaller, $larger)
		$smaller = $larger
		$larger = sum
		$m = $m + 1
	}
	$larger
}

main! = |arguments| {
	count = match arguments.get(0) {
		Ok(word) =>
			match U64.from_str(word) {
				Ok(given) if given >= 1 => given
				_ => crash "usage: fibonacci_bignum N, N at least 1"
			}
		Err(_) => crash "usage: fibonacci_bignum N, N at least 1"
	}
	digits = match Str.from_utf8(digits_of(fib(count))) {
		Ok(text) => text
		Err(_) => crash "fibonacci_bignum: digits are ASCII"
	}
	echo!("${digits}\n")
	Ok({})
}
