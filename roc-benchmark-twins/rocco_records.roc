# Owned by kava-rust (fair capability-equivalent twin of kava-programs/rocco_records.kava:
# idiomatic Vec3/Quat/Pose records + List(Pose)/List(Vec3)/List(Quat), plain crash "oob",
# const nodes=63, points=1000; only ROUNDS is a CLI argument).

Vec3 : { x : F64, y : F64, z : F64 }
Quat : { x : F64, y : F64, z : F64, w : F64 }
Pose : { pos : Vec3, rot : Quat }

Scene : {
	local_poses : List(Pose),
	world_poses : List(Pose),
	spins : List(Quat),
	axes : List(Vec3),
	points : List(Vec3),
}

at_pose : List(Pose), U64 -> Pose
at_pose = |xs, i|
	match xs.get(i) {
		Ok(v) => v
		Err(_) => crash "oob"
	}

put_pose : List(Pose), U64, Pose -> List(Pose)
put_pose = |xs, i, v|
	match xs.set(i, v) {
		Ok(w) => w
		Err(OutOfBounds) => crash "oob"
	}

at_quat : List(Quat), U64 -> Quat
at_quat = |xs, i|
	match xs.get(i) {
		Ok(v) => v
		Err(_) => crash "oob"
	}

at_vec : List(Vec3), U64 -> Vec3
at_vec = |xs, i|
	match xs.get(i) {
		Ok(v) => v
		Err(_) => crash "oob"
	}

at_f64 : List(F64), U64 -> F64
at_f64 = |xs, i|
	match xs.get(i) {
		Ok(v) => v
		Err(_) => crash "oob"
	}

# RoccoVector: Vec3.

vector_add : Vec3, Vec3 -> Vec3
vector_add = |left, right| {
	x: left.x + right.x,
	y: left.y + right.y,
	z: left.z + right.z,
}

vector_scale : Vec3, F64 -> Vec3
vector_scale = |v, factor| {
	x: v.x * factor,
	y: v.y * factor,
	z: v.z * factor,
}

vector_dot : Vec3, Vec3 -> F64
vector_dot = |left, right|
	left.x * right.x + left.y * right.y + left.z * right.z

vector_cross : Vec3, Vec3 -> Vec3
vector_cross = |left, right| {
	x: left.y * right.z - left.z * right.y,
	y: left.z * right.x - left.x * right.z,
	z: left.x * right.y - left.y * right.x,
}

vector_length : Vec3 -> F64
vector_length = |v| vector_dot(v, v).sqrt()

vector_normalize : Vec3 -> Vec3
vector_normalize = |v| {
	size = vector_length(v)
	if size == 0.0 {
		{ x: 0.0, y: 0.0, z: 0.0 }
	} else {
		vector_scale(v, 1.0 / size)
	}
}

# RoccoRotation: Quat.

rotation_multiply : Quat, Quat -> Quat
rotation_multiply = |outer, inner| {
	x: outer.w * inner.x + outer.x * inner.w + outer.y * inner.z - outer.z * inner.y,
	y: outer.w * inner.y - outer.x * inner.z + outer.y * inner.w + outer.z * inner.x,
	z: outer.w * inner.z + outer.x * inner.y - outer.y * inner.x + outer.z * inner.w,
	w: outer.w * inner.w - outer.x * inner.x - outer.y * inner.y - outer.z * inner.z,
}

between_opposite : Vec3 -> Quat
between_opposite = |from| {
	side =
		if from.x.abs() < 0.9 {
			{ x: 1.0, y: 0.0, z: 0.0 }
		} else {
			{ x: 0.0, y: 0.0, z: 1.0 }
		}
	n = vector_normalize(vector_cross(from, side))
	{ x: n.x, y: n.y, z: n.z, w: 0.0 }
}

between_turn : Vec3, Vec3, F64 -> Quat
between_turn = |from, to, scalar| {
	bc = vector_cross(from, to)
	crossed_squared = bc.x * bc.x + bc.y * bc.y + bc.z * bc.z
	norm = (crossed_squared + scalar * scalar).sqrt()
	{
		x: bc.x / norm,
		y: bc.y / norm,
		z: bc.z / norm,
		w: scalar / norm,
	}
}

rotation_between : Vec3, Vec3 -> Quat
rotation_between = |from, to| {
	scalar = 1.0 + vector_dot(from, to)
	if scalar < 0.000001 {
		between_opposite(from)
	} else {
		between_turn(from, to, scalar)
	}
}

rotation_rotate : Vec3, Quat -> Vec3
rotation_rotate = |v, turn| {
	axis = { x: turn.x, y: turn.y, z: turn.z }
	rc = vector_cross(axis, v)
	tc = vector_scale(rc, 2.0)
	ts = vector_scale(tc, turn.w)
	tx = vector_cross(axis, tc)
	vector_add(v, vector_add(ts, tx))
}

normalized_turn : Quat -> Quat
normalized_turn = |turn| {
	size = (turn.x * turn.x + turn.y * turn.y + turn.z * turn.z + turn.w * turn.w).sqrt()
	if size == 0.0 {
		{ x: 0.0, y: 0.0, z: 0.0, w: 1.0 }
	} else {
		{
			x: turn.x / size,
			y: turn.y / size,
			z: turn.z / size,
			w: turn.w / size,
		}
	}
}

# RoccoPose: Pose.

pose_compose : Pose, Pose -> Pose
pose_compose = |parent, child| {
	pos: vector_add(parent.pos, rotation_rotate(child.pos, parent.rot)),
	rot: rotation_multiply(parent.rot, child.rot),
}

# The scene.

modulus : U64
modulus = 2147483647

next_seed : U64 -> U64
next_seed = |seed| (seed * 16807) % modulus

unit_of : U64 -> F64
unit_of = |seed| seed.to_f64() / 1073741823.5 - 1.0

drawn_vec : List(F64), U64 -> Vec3
drawn_vec = |drawn, at| {
	x: at_f64(drawn, at),
	y: at_f64(drawn, at + 1),
	z: at_f64(drawn, at + 2),
}

make_scene : U64, U64 -> Scene
make_scene = |nodes, num_points| {
	var $local_poses = List.with_capacity(nodes)
	var $world_poses = List.with_capacity(nodes)
	var $spins = List.with_capacity(nodes)
	var $axes = List.with_capacity(nodes)
	var $points = List.with_capacity(num_points)
	var $seed = 20261128

	var $i = 0
	while $i < nodes {
		var $drawn = List.with_capacity(15)
		var $k = 0
		while $k < 15 {
			$seed = next_seed($seed)
			$drawn = $drawn.append(unit_of($seed))
			$k = $k + 1
		}
		sfrom = vector_normalize(drawn_vec($drawn, 3))
		sto = vector_normalize(drawn_vec($drawn, 6))
		snudged = vector_normalize(vector_add(sto, vector_scale(drawn_vec($drawn, 9), 0.05)))
		$local_poses = $local_poses.append({
			pos: drawn_vec($drawn, 0),
			rot: rotation_between(sfrom, sto),
		})
		$spins = $spins.append(rotation_between(sto, snudged))
		$axes = $axes.append(vector_normalize(drawn_vec($drawn, 12)))
		$i = $i + 1
	}

	var $j = 0
	while $j < num_points {
		var $drawn = List.with_capacity(3)
		var $k = 0
		while $k < 3 {
			$seed = next_seed($seed)
			$drawn = $drawn.append(unit_of($seed))
			$k = $k + 1
		}
		$points = $points.append(drawn_vec($drawn, 0))
		$j = $j + 1
	}

	zero_pose : Pose
	zero_pose = {
		pos: { x: 0.0, y: 0.0, z: 0.0 },
		rot: { x: 0.0, y: 0.0, z: 0.0, w: 0.0 },
	}
	$i = 0
	while $i < nodes {
		$world_poses = $world_poses.append(zero_pose)
		$i = $i + 1
	}

	{
		local_poses: $local_poses,
		world_poses: $world_poses,
		spins: $spins,
		axes: $axes,
		points: $points,
	}
}

FrameOut : { local_poses : List(Pose), world_poses : List(Pose), sum : F64 }

frame : List(Pose), List(Pose), List(Quat), List(Vec3), List(Vec3), U64, U64 -> FrameOut
frame = |local_poses_in, world_poses_in, spins, axes, points, nodes, num_points| {
	var $local_poses = local_poses_in
	var $world_poses = world_poses_in

	var $i = 0
	while $i < nodes {
		cur = at_pose($local_poses, $i)
		turned = normalized_turn(rotation_multiply(cur.rot, at_quat(spins, $i)))
		$local_poses = put_pose($local_poses, $i, { ..cur, rot: turned })
		$i = $i + 1
	}

	$world_poses = put_pose($world_poses, 0, at_pose($local_poses, 0))
	$i = 1
	while $i < nodes {
		parent = ($i - 1) // 2
		$world_poses = put_pose($world_poses, $i, pose_compose(at_pose($world_poses, parent), at_pose($local_poses, $i)))
		$i = $i + 1
	}

	var $sum = 0.0
	$i = 0
	while $i < nodes {
		wp = at_pose($world_poses, $i)
		bt = rotation_between(vector_normalize(wp.pos), rotation_rotate(at_vec(axes, $i), wp.rot))
		$sum = $sum + bt.x + bt.y + bt.z + bt.w
		$i = $i + 1
	}

	var $j = 0
	while $j < num_points {
		wp = at_pose($world_poses, $j % nodes)
		moved = vector_add(wp.pos, rotation_rotate(at_vec(points, $j), wp.rot))
		$sum = $sum + moved.x + moved.y + moved.z
		$j = $j + 1
	}

	{ local_poses: $local_poses, world_poses: $world_poses, sum: $sum }
}

size_given : List(Str), U64 -> U64
size_given = |arguments, place|
	match arguments.get(place) {
		Ok(word) =>
			match U64.from_str(word) {
				Ok(given) if given >= 1 => given
				_ => crash "usage: rocco_records ROUNDS, at least 1"
			}
		Err(_) => crash "usage: rocco_records ROUNDS, at least 1"
	}

main! = |arguments| {
	rounds = size_given(arguments, 0)
	nodes = 63
	num_points = 1000
	sc = make_scene(nodes, num_points)
	var $local_poses = sc.local_poses
	var $world_poses = sc.world_poses
	var $total = 0.0
	var $r = 0
	while $r < rounds {
		res = frame($local_poses, $world_poses, sc.spins, sc.axes, sc.points, nodes, num_points)
		$local_poses = res.local_poses
		$world_poses = res.world_poses
		$total = $total + res.sum
		$r = $r + 1
	}
	checksum = ($total * 1000000.0).to_i64_wrap()
	echo!("${checksum.to_str()}\n")
	Ok({})
}
