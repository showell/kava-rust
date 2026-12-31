# Owned by kava-rust (fair capability-equivalent twin: plain crash + const
# nodes=63, points=1000; only ROUNDS is a CLI argument).
# rocco.roc: the rocco race's Roc twin of kava's
# kava_programs/benchmarks/rocco.kava, routine for routine and in the same
# data shapes (WORKING.md, "A race's two programs are equivalent first"). One
# frame of Rocco's 3D game math, Braeden Foster's engine, run ROUNDS times
# over NODES poses in a binary tree and POINTS points; it prints the checksum
# alone, the sum of every frame's betweens' four components and moved points'
# three, times a million, truncated toward zero. ROUNDS, NODES and POINTS are
# the run's arguments, since Roc runs at compile time any call whose arguments
# are all known then.
#
# Like kava's, it has no records: a vector is 3 F64s at a stride of 3 and a
# rotation 4 at a stride of 4 (x, y, z, then w at offset W), and a routine that
# gives one writes it at a place it is given. Where the two still differ:
#
# - kava's arrays are separate globals; here they are regions of one list,
#   memory, since a Roc function gives back one value and a routine writes
#   both its scratch and its output. Every routine takes memory and gives it
#   back, its one reference, so each write is in place. A region's place is
#   its start plus the index kava passes; each read and write is
#   bounds-checked, as kava's are.
# - The scratch regions are kava's scratch arrays, one each, in kava's order.
# - frame writes its sum into memory's FRAME_SUM slot once, at its end, for
#   main to read, where kava's frame returns it.
# - The scene's draws are inlined in its loops, since they give back both the
#   numbers and the seed; kava's draws writes the numbers and returns the seed.

## The strides, and a rotation's w at offset W.
vector : U64
vector = 3

rotation : U64
rotation = 4

w : U64
w = 3

## The scratch regions, kava's scratch arrays in its order.
drawn : U64
drawn = 0

scene_from : U64
scene_from = 15

scene_to : U64
scene_to = 18

scene_nudge : U64
scene_nudge = 21

scene_nudged_sum : U64
scene_nudged_sum = 24

scene_nudged : U64
scene_nudged = 27

scene_axis : U64
scene_axis = 30

scene_turn : U64
scene_turn = 33

side : U64
side = 37

opposite_cross : U64
opposite_cross = 40

between_cross : U64
between_cross = 43

rotate_cross : U64
rotate_cross = 46

twice_cross : U64
twice_cross = 49

twice_scaled : U64
twice_scaled = 52

twice_crossed : U64
twice_crossed = 55

rotate_sum : U64
rotate_sum = 58

compose_rotated : U64
compose_rotated = 61

frame_turn : U64
frame_turn = 64

between_from : U64
between_from = 68

between_to : U64
between_to = 71

between_turn : U64
between_turn = 74

moved_turned : U64
moved_turned = 78

moved : U64
moved = 81

frame_sum : U64
frame_sum = 84

## Where the scene's and the poses' regions start, after the scratch.
regions : U64
regions = 85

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

# RoccoVector: Rocco's Vec3.

## left + right, one axis at a time.
vector_add : List(F64), U64, U64, U64 -> List(F64)
vector_add = |memory, left, right, out| {
	m0 = put(memory, out, at(memory, left) + at(memory, right))
	m1 = put(m0, out + 1, at(m0, left + 1) + at(m0, right + 1))
	put(m1, out + 2, at(m1, left + 2) + at(m1, right + 2))
}

## Each axis times factor.
vector_scale : List(F64), U64, F64, U64 -> List(F64)
vector_scale = |memory, source, factor, out| {
	m0 = put(memory, out, at(memory, source) * factor)
	m1 = put(m0, out + 1, at(m0, source + 1) * factor)
	put(m1, out + 2, at(m1, source + 2) * factor)
}

vector_dot : List(F64), U64, U64 -> F64
vector_dot = |memory, left, right|
	at(memory, left) * at(memory, right) + at(memory, left + 1) * at(memory, right + 1) + at(memory, left + 2) * at(memory, right + 2)

## Right-handed: the cross of x and y is z.
vector_cross : List(F64), U64, U64, U64 -> List(F64)
vector_cross = |memory, left, right, out| {
	m0 = put(memory, out, at(memory, left + 1) * at(memory, right + 2) - at(memory, left + 2) * at(memory, right + 1))
	m1 = put(m0, out + 1, at(m0, left + 2) * at(m0, right) - at(m0, left) * at(m0, right + 2))
	put(m1, out + 2, at(m1, left) * at(m1, right + 1) - at(m1, left + 1) * at(m1, right))
}

vector_length : List(F64), U64 -> F64
vector_length = |memory, source| vector_dot(memory, source, source).sqrt()

## Length 1 in the same direction; zero stays zero.
vector_normalize : List(F64), U64, U64 -> List(F64)
vector_normalize = |memory, source, out| {
	size = vector_length(memory, source)
	if size == 0.0 {
		m0 = put(memory, out, 0.0)
		m1 = put(m0, out + 1, 0.0)
		put(m1, out + 2, 0.0)
	} else {
		vector_scale(memory, source, 1.0 / size, out)
	}
}

# RoccoRotation: Rocco's Quat.

## The two turns as one: inner first, then outer.
rotation_multiply : List(F64), U64, U64, U64 -> List(F64)
rotation_multiply = |memory, outer, inner, out| {
	m0 = put(memory, out, at(memory, outer + w) * at(memory, inner) + at(memory, outer) * at(memory, inner + w) + at(memory, outer + 1) * at(memory, inner + 2) - at(memory, outer + 2) * at(memory, inner + 1))
	m1 = put(m0, out + 1, at(m0, outer + w) * at(m0, inner + 1) - at(m0, outer) * at(m0, inner + 2) + at(m0, outer + 1) * at(m0, inner + w) + at(m0, outer + 2) * at(m0, inner))
	m2 = put(m1, out + 2, at(m1, outer + w) * at(m1, inner + 2) + at(m1, outer) * at(m1, inner + 1) - at(m1, outer + 1) * at(m1, inner) + at(m1, outer + 2) * at(m1, inner + w))
	put(m2, out + w, at(m2, outer + w) * at(m2, inner + w) - at(m2, outer) * at(m2, inner) - at(m2, outer + 1) * at(m2, inner + 1) - at(m2, outer + 2) * at(m2, inner + 2))
}

## between's first branch, from and to opposite: a half turn about an axis
## square to from.
between_opposite : List(F64), U64, U64 -> List(F64)
between_opposite = |memory, from, out| {
	sided =
		if at(memory, from).abs() < 0.9 {
			put(put(put(memory, side, 1.0), side + 1, 0.0), side + 2, 0.0)
		} else {
			put(put(put(memory, side, 0.0), side + 1, 0.0), side + 2, 1.0)
		}
	crossed = vector_cross(sided, from, side, opposite_cross)
	normalized = vector_normalize(crossed, opposite_cross, out)
	put(normalized, out + w, 0.0)
}

## between's second branch: Rocco's one sum, left to right, its first three
## terms named crossed_squared.
between_turn_of : List(F64), U64, U64, F64, U64 -> List(F64)
between_turn_of = |memory, from, to, scalar, out| {
	m0 = vector_cross(memory, from, to, between_cross)
	crossed_squared = at(m0, between_cross) * at(m0, between_cross) + at(m0, between_cross + 1) * at(m0, between_cross + 1) + at(m0, between_cross + 2) * at(m0, between_cross + 2)
	norm = (crossed_squared + scalar * scalar).sqrt()
	m1 = put(m0, out, at(m0, between_cross) / norm)
	m2 = put(m1, out + 1, at(m1, between_cross + 1) / norm)
	m3 = put(m2, out + 2, at(m2, between_cross + 2) / norm)
	put(m3, out + w, scalar / norm)
}

## The shortest turn that sends from to to, both unit length.
rotation_between : List(F64), U64, U64, U64 -> List(F64)
rotation_between = |memory, from, to, out| {
	scalar = 1.0 + vector_dot(memory, from, to)
	if scalar < 0.000001 {
		between_opposite(memory, from, out)
	} else {
		between_turn_of(memory, from, to, scalar, out)
	}
}

## source turned by turn, which must be unit length; turn's first three
## numbers are its axis part.
rotation_rotate : List(F64), U64, U64, U64 -> List(F64)
rotation_rotate = |memory, source, turn, out| {
	m0 = vector_cross(memory, turn, source, rotate_cross)
	m1 = vector_scale(m0, rotate_cross, 2.0, twice_cross)
	m2 = vector_scale(m1, twice_cross, at(m1, turn + w), twice_scaled)
	m3 = vector_cross(m2, turn, twice_cross, twice_crossed)
	m4 = vector_add(m3, twice_scaled, twice_crossed, rotate_sum)
	vector_add(m4, source, rotate_sum, out)
}

## Not Rocco's: RoccoVector's normalize over a rotation's four numbers, zero
## giving the identity.
normalized_turn : List(F64), U64, U64 -> List(F64)
normalized_turn = |memory, turn, out| {
	size = (at(memory, turn) * at(memory, turn) + at(memory, turn + 1) * at(memory, turn + 1) + at(memory, turn + 2) * at(memory, turn + 2) + at(memory, turn + w) * at(memory, turn + w)).sqrt()
	if size == 0.0 {
		put(put(put(put(memory, out, 0.0), out + 1, 0.0), out + 2, 0.0), out + w, 1.0)
	} else {
		m0 = put(memory, out, at(memory, turn) / size)
		m1 = put(m0, out + 1, at(m0, turn + 1) / size)
		m2 = put(m1, out + 2, at(m1, turn + 2) / size)
		put(m2, out + w, at(m2, turn + w) / size)
	}
}

# RoccoPose: Rocco's Pose, a position and a rotation at one node's places.

## The world pose of the child, given in the parent's space: it turns by the
## child's rotation first, then by the parent's.
pose_compose : List(F64), U64, U64, U64, U64, U64, U64 -> List(F64)
pose_compose = |memory, parent_position, parent_rotation, child_position, child_rotation, out_position, out_rotation| {
	m0 = rotation_rotate(memory, child_position, parent_rotation, compose_rotated)
	m1 = vector_add(m0, parent_position, compose_rotated, out_position)
	rotation_multiply(m1, parent_rotation, child_rotation, out_rotation)
}

# The scene.

## The Park-Miller generator's modulus: every product is below 2^46.
modulus : U64
modulus = 2147483647

## The generator's next seed, and a seed as a number from -1 up to 1.
next_seed : U64 -> U64
next_seed = |seed| (seed * 16807) % modulus

unit_of : U64 -> F64
unit_of = |seed| seed.to_f64() / 1073741823.5 - 1.0

## Copies a vector, or a rotation, from one place to another.
copy_vector : List(F64), U64, U64 -> List(F64)
copy_vector = |memory, source, out| {
	m0 = put(memory, out, at(memory, source))
	m1 = put(m0, out + 1, at(m0, source + 1))
	put(m1, out + 2, at(m1, source + 2))
}

copy_rotation : List(F64), U64, U64 -> List(F64)
copy_rotation = |memory, source, out| {
	m0 = copy_vector(memory, source, out)
	put(m0, out + w, at(m0, source + w))
}

## The regions' starts for NODES nodes: local positions, local rotations,
## world positions, world rotations, spins, axes, then points.
local_positions : U64 -> U64
local_positions = |_nodes| regions

local_rotations : U64 -> U64
local_rotations = |nodes| local_positions(nodes) + vector * nodes

world_positions : U64 -> U64
world_positions = |nodes| local_rotations(nodes) + rotation * nodes

world_rotations : U64 -> U64
world_rotations = |nodes| world_positions(nodes) + vector * nodes

spins : U64 -> U64
spins = |nodes| world_rotations(nodes) + rotation * nodes

axes : U64 -> U64
axes = |nodes| spins(nodes) + rotation * nodes

points_at : U64 -> U64
points_at = |nodes| axes(nodes) + vector * nodes

## Memory for the scratch and every region, all zeros; the worlds stay zeros
## until a frame writes them, as kava's do.
zeros : U64 -> List(F64)
zeros = |count| {
	var $memory = List.with_capacity(count)
	var $k = 0
	while $k < count {
		$memory = $memory.append(0.0)
		$k = $k + 1
	}
	$memory
}

## The scene: each node's local pose, spin and axis, then every point, drawn
## in kava's order.
scene : U64, U64 -> List(F64)
scene = |nodes, points| {
	var $memory = zeros(points_at(nodes) + vector * points)
	var $seed = 20261128
	var $i = 0
	while $i < nodes {
		var $k = 0
		while $k < 15 {
			$seed = next_seed($seed)
			$memory = put($memory, drawn + $k, unit_of($seed))
			$k = $k + 1
		}
		$memory = copy_vector($memory, drawn, local_positions(nodes) + $i * vector)
		$memory = vector_normalize($memory, drawn + 3, scene_from)
		$memory = vector_normalize($memory, drawn + 6, scene_to)
		$memory = rotation_between($memory, scene_from, scene_to, scene_turn)
		$memory = copy_rotation($memory, scene_turn, local_rotations(nodes) + $i * rotation)
		$memory = vector_scale($memory, drawn + 9, 0.05, scene_nudge)
		$memory = vector_add($memory, scene_to, scene_nudge, scene_nudged_sum)
		$memory = vector_normalize($memory, scene_nudged_sum, scene_nudged)
		$memory = rotation_between($memory, scene_to, scene_nudged, scene_turn)
		$memory = copy_rotation($memory, scene_turn, spins(nodes) + $i * rotation)
		$memory = vector_normalize($memory, drawn + 12, scene_axis)
		$memory = copy_vector($memory, scene_axis, axes(nodes) + $i * vector)
		$i = $i + 1
	}
	var $j = 0
	while $j < points {
		var $k = 0
		while $k < 3 {
			$seed = next_seed($seed)
			$memory = put($memory, drawn + $k, unit_of($seed))
			$k = $k + 1
		}
		$memory = copy_vector($memory, drawn, points_at(nodes) + $j * vector)
		$j = $j + 1
	}
	$memory
}

## A frame, as kava's: its four loops in a row, one running sum from 0,
## written to frame_sum at the end.
frame : List(F64), U64, U64 -> List(F64)
frame = |memory, nodes, points| {
	lp = local_positions(nodes)
	lr = local_rotations(nodes)
	wp = world_positions(nodes)
	wr = world_rotations(nodes)
	sp = spins(nodes)
	ax = axes(nodes)
	pt = points_at(nodes)
	var $memory = memory
	# A: each local rotation turned by its spin and normalised; its position kept.
	var $i = 0
	while $i < nodes {
		$memory = rotation_multiply($memory, lr + $i * rotation, sp + $i * rotation, frame_turn)
		$memory = normalized_turn($memory, frame_turn, lr + $i * rotation)
		$i = $i + 1
	}
	# B: the root's world pose is its local one, and every other's is composed
	# from its parent's.
	$memory = copy_vector($memory, lp, wp)
	$memory = copy_rotation($memory, lr, wr)
	$i = 1
	while $i < nodes {
		parent = ($i - 1) // 2
		$memory = pose_compose($memory, wp + parent * vector, wr + parent * rotation, lp + $i * vector, lr + $i * rotation, wp + $i * vector, wr + $i * rotation)
		$i = $i + 1
	}
	# C: each between's four components added to the frame's sum.
	var $sum = 0.0
	$i = 0
	while $i < nodes {
		$memory = vector_normalize($memory, wp + $i * vector, between_from)
		$memory = rotation_rotate($memory, ax + $i * vector, wr + $i * rotation, between_to)
		$memory = rotation_between($memory, between_from, between_to, between_turn)
		$sum = $sum + at($memory, between_turn) + at($memory, between_turn + 1) + at($memory, between_turn + 2) + at($memory, between_turn + w)
		$i = $i + 1
	}
	# D: each moved point's three numbers added to the same sum.
	var $j = 0
	while $j < points {
		node = $j % nodes
		$memory = rotation_rotate($memory, pt + $j * vector, wr + node * rotation, moved_turned)
		$memory = vector_add($memory, wp + node * vector, moved_turned, moved)
		$sum = $sum + at($memory, moved) + at($memory, moved + 1) + at($memory, moved + 2)
		$j = $j + 1
	}
	put($memory, frame_sum, $sum)
}

## The size at `place` among the run's arguments, at least 1.
size_given : List(Str), U64 -> U64
size_given = |arguments, place|
	match arguments.get(place) {
		Ok(word) =>
			match U64.from_str(word) {
				Ok(given) if given >= 1 => given
				_ => crash "usage: rocco ROUNDS, at least 1"
			}
		Err(_) => crash "usage: rocco ROUNDS, at least 1"
	}

main! = |arguments| {
	rounds = size_given(arguments, 0)
	nodes = 63
	points = 1000
	var $memory = scene(nodes, points)
	var $total = 0.0
	var $r = 0
	while $r < rounds {
		$memory = frame($memory, nodes, points)
		$total = $total + at($memory, frame_sum)
		$r = $r + 1
	}
	# Truncated toward zero, as kava's truncate_to_i64: far below 2^53 here.
	checksum = ($total * 1000000.0).to_i64_wrap()
	echo!("${checksum.to_str()}\n")
	Ok({})
}
