use crate::lattice::CoordinatePacker;
use crate::tree::Tree;

const NEG: u16 = u16::MAX; // -1 in two's complement u16

const BASES: [[[u16; 3]; 3]; 8] = [
	// repeated 90 degree rotations [x', y', z'] = [-y, x, z]
	[[1, 0, 0], [0, 1, 0], [0, 0, 1]],
	[[0, 1, 0], [NEG, 0, 0], [0, 0, 1]],
	[[NEG, 0, 0], [0, NEG, 0], [0, 0, 1]],
	[[0, NEG, 0], [1, 0, 0], [0, 0, 1]],
	// flip [x', y', z'] = [x, -y, -z], then repeated rotations
	[[1, 0, 0], [0, NEG, 0], [0, 0, NEG]],
	[[0, NEG, 0], [NEG, 0, 0], [0, 0, NEG]],
	[[NEG, 0, 0], [0, 1, 0], [0, 0, NEG]],
	[[0, 1, 0], [1, 0, 0], [0, 0, NEG]],
];

const TRANSITIONS: [[u8; 8]; 8] = [
	[0, 7, 3, 4, 1, 6, 2, 5],
	[1, 6, 0, 7, 2, 5, 3, 4],
	[2, 5, 1, 6, 3, 4, 0, 7],
	[3, 4, 2, 5, 0, 7, 1, 6],
	[4, 3, 7, 0, 5, 2, 6, 1],
	[5, 2, 4, 3, 6, 1, 7, 0],
	[6, 1, 5, 2, 7, 0, 4, 3],
	[7, 0, 6, 1, 4, 3, 5, 2],
];

#[inline]
fn vadd(a: [u16; 3], b: [u16; 3]) -> [u16; 3] {
	[
		a[0].wrapping_add(b[0]),
		a[1].wrapping_add(b[1]),
		a[2].wrapping_add(b[2]),
	]
}

#[inline]
fn vsub(a: [u16; 3], b: [u16; 3]) -> [u16; 3] {
	[
		a[0].wrapping_sub(b[0]),
		a[1].wrapping_sub(b[1]),
		a[2].wrapping_sub(b[2]),
	]
}

#[inline]
fn vmul(a: [u16; 3], s: u16) -> [u16; 3] {
	[
		a[0].wrapping_mul(s),
		a[1].wrapping_mul(s),
		a[2].wrapping_mul(s),
	]
}

#[derive(Clone, Copy)]
struct StackFrame {
	log_size: u8,
	orient: u8,
	entry_origin: bool,
	origin: [u16; 3],
}

impl StackFrame {
	const DUMMY: Self = Self {
		log_size: 0,
		orient: 0,
		entry_origin: false,
		origin: [0, 0, 0],
	};
}

pub fn fractal_tree3d(packer: &CoordinatePacker<3>) -> Tree {
	let log_size = packer.log_size;
	let end: u16 = (1 << log_size) - 1;
	let dense_len: usize = 1 << (3 * log_size);
	let mut parent: Box<[u32]> = vec![0; dense_len].into();

	let half: u16 = 1 << (log_size - 1);
	let root = packer.pack(&[half - 1, half - 1, half - 1]);
	let p001 = packer.pack(&[half - 1, half - 1, half]);
	let p010 = packer.pack(&[half - 1, half, half - 1]);
	let p011 = packer.pack(&[half - 1, half, half]);
	let p100 = packer.pack(&[half, half - 1, half - 1]);
	let p101 = packer.pack(&[half, half - 1, half]);
	let p110 = packer.pack(&[half, half, half - 1]);
	let p111 = packer.pack(&[half, half, half]);

	parent[root as usize] = root;
	parent[p001 as usize] = root;
	parent[p010 as usize] = root;
	parent[p011 as usize] = p001;
	parent[p100 as usize] = root;
	parent[p101 as usize] = p001;
	parent[p110 as usize] = p010;
	parent[p111 as usize] = p011;

	let log_half = log_size - 1;
	if log_half == 0 {
		return Tree { parent, root };
	}

	let next0 = TRANSITIONS[0];
	let origins0 = [
		[0, 0, 0],
		[0, 0, end],
		[0, end, 0],
		[0, end, end],
		[end, 0, 0],
		[end, 0, end],
		[end, end, 0],
		[end, end, end],
	];

	let mut stack = [StackFrame::DUMMY; 72];
	for oct in 0..8 {
		stack[oct] = StackFrame {
			log_size: log_half,
			orient: next0[oct],
			entry_origin: false,
			origin: origins0[oct],
		};
	}
	let mut sp = 8usize;

	while sp > 0 {
		sp -= 1;
		let frame = stack[sp];

		let o = frame.origin;
		let [u, v, w] = BASES[frame.orient as usize];

		let log_half = frame.log_size - 1;
		let half: u16 = 1 << log_half;
		let end: u16 = (1 << frame.log_size) - 1;

		let diag = vadd(vadd(u, v), w);
		let m = vadd(o, vmul(diag, half));

		let p000 = packer.pack(&vsub(m, diag));
		let p001 = packer.pack(&vsub(m, vadd(u, v)));
		let p010 = packer.pack(&vsub(m, vadd(u, w)));
		let p011 = packer.pack(&vsub(m, u));
		let p100 = packer.pack(&vsub(m, vadd(v, w)));
		let p101 = packer.pack(&vsub(m, v));
		let p110 = packer.pack(&vsub(m, w));
		let p111 = packer.pack(&m);

		if frame.entry_origin {
			parent[p001 as usize] = p000;
			parent[p010 as usize] = p000;
			parent[p011 as usize] = p001;
			parent[p100 as usize] = p000;
			parent[p101 as usize] = p001;
			parent[p110 as usize] = p010;
			parent[p111 as usize] = p011;
		} else {
			parent[p000 as usize] = p001;
			parent[p001 as usize] = p011;
			parent[p010 as usize] = p000;
			parent[p011 as usize] = p111;
			parent[p100 as usize] = p000;
			parent[p101 as usize] = p001;
			parent[p110 as usize] = p010;
		}

		if log_half > 0 {
			let ue = vmul(u, end);
			let ve = vmul(v, end);
			let we = vmul(w, end);
			let next = TRANSITIONS[frame.orient as usize];

			let origins = [
				o,
				vadd(o, we),
				vadd(o, ve),
				vadd(vadd(o, ve), we),
				vadd(o, ue),
				vadd(vadd(o, ue), we),
				vadd(vadd(o, ue), ve),
				vadd(vadd(vadd(o, ue), ve), we),
			];

			let origin_oct = if frame.entry_origin { 0 } else { 7 };
			for oct in 0..8 {
				stack[sp + oct] = StackFrame {
					log_size: log_half,
					orient: next[oct],
					entry_origin: oct == origin_oct,
					origin: origins[oct],
				};
			}
			sp += 8;
		}
	}

	Tree { parent, root }
}
