# Owned by kava-rust (fair capability-equivalent twin: plain crash + const
# count=1000; only ROUNDS is a CLI argument).
# cross_scratch_arrays.roc: the Roc twin of kava's
# kava_programs/benchmarks/cross_scratch_arrays.kava, routine for routine, a
# case study for the rocco race's gap (q480). As rocco.roc is rocco.kava's,
# its arrays are regions of one list, memory, which each routine takes and
# gives back, so each write is in place and each read and write is
# bounds-checked, as kava's are. ROUNDS and POINTS are the run's arguments,
# since Roc runs at compile time any call whose arguments are all known then.

## The regions: the scratch cross, the axis, then the points.
crossed : U64
crossed = 0

axis : U64
axis = 3

points : U64
points = 6

## The number at `place`.
at : List(F64), U64 -> F64
at = |memory, place|
	match memory.get(place) {
		Ok(number) => number
		Err(_) => crash "oob"
	}

## `memory` with `number` at `place`, which must be there.
put : List(F64), U64, F64 -> List(F64)
put = |memory, place, number|
	match memory.set(place, number) {
		Ok(written) => written
		Err(OutOfBounds) => crash "oob"
	}

## Right-handed: the cross of x and y is z.
vector_cross : List(F64), U64, U64, U64 -> List(F64)
vector_cross = |memory, left, right, out| {
	m0 = put(memory, out, at(memory, left + 1) * at(memory, right + 2) - at(memory, left + 2) * at(memory, right + 1))
	m1 = put(m0, out + 1, at(m0, left + 2) * at(m0, right) - at(m0, left) * at(m0, right + 2))
	put(m1, out + 2, at(m1, left) * at(m1, right + 1) - at(m1, left + 1) * at(m1, right))
}

## A round: every point crossed with the axis, the crosses' numbers summed,
## then the axis nudged. It gives back the list and the sum as a pair, a shape
## kava's round doesn't have: Roc gives back the list it changed, where kava's
## round changes its global arrays in place.
round : List(F64), U64 -> (List(F64), F64)
round = |memory, count| {
	var $memory = memory
	var $sum = 0.0
	var $j = 0
	while $j < count {
		$memory = vector_cross($memory, points + $j * 3, axis, crossed)
		$sum = $sum + at($memory, crossed) + at($memory, crossed + 1) + at($memory, crossed + 2)
		$j = $j + 1
	}
	nudged = put($memory, axis + 2, at($memory, axis + 2) + 0.000001)
	(nudged, $sum)
}

## The size at `place` among the run's arguments, at least 1.
size_given : List(Str), U64 -> U64
size_given = |arguments, place|
	match arguments.get(place) {
		Ok(word) =>
			match U64.from_str(word) {
				Ok(given) if given >= 1 => given
				_ => crash "usage: cross_scratch_arrays ROUNDS, at least 1"
			}
		Err(_) => crash "usage: cross_scratch_arrays ROUNDS, at least 1"
	}

main! = |arguments| {
	rounds = size_given(arguments, 0)
	count = 1000
	var $memory = [0.0, 0.0, 0.0, 0.6, 0.0, 0.8]
	var $k = 0
	while $k < count * 3 {
		$memory = $memory.append((($k % 17).to_f64()) / 16.0 - 0.5)
		$k = $k + 1
	}
	var $total = 0.0
	var $r = 0
	while $r < rounds {
		(next, sum) = round($memory, count)
		$memory = next
		$total = $total + sum
		$r = $r + 1
	}
	checksum = ($total * 1000000.0).to_i64_wrap()
	echo!("${checksum.to_str()}\n")
	Ok({})
}
