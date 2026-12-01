use crate::lattice::CoordinatePacker;
use crate::tree::Tree;

#[derive(Clone, Copy)]
struct StackFrame {
	log_size: u8,
	origin: [u16; 2],
	direction: [u16; 2],
	entry_origin: bool,
}

impl StackFrame {
	const DUMMY: Self = Self {
		log_size: 0,
		origin: [0, 0],
		direction: [0, 0],
		entry_origin: false,
	};
}

pub fn fractal_tree2d(packer: &CoordinatePacker<2>) -> Tree {
	let log_size = packer.log_size;
	let end: u16 = (1 << log_size) - 1;
	let dense_len = 1usize << (2 * log_size as usize);

	let mut parent: Box<[u32]> = vec![0; dense_len].into();

	let half: u16 = 1 << (log_size - 1);
	let root = packer.pack(&[half - 1, half - 1]);
	let p1 = packer.pack(&[half - 1, half]);
	let p2 = packer.pack(&[half, half - 1]);
	let p3 = packer.pack(&[half, half]);

	parent[root as usize] = root;
	parent[p1 as usize] = root;
	parent[p2 as usize] = root;
	parent[p3 as usize] = p1;

	let log_half = log_size - 1;
	if log_half == 0 {
		return Tree { parent, root };
	}

	let neg1 = 1u16.wrapping_neg();
	let mut stack = [StackFrame::DUMMY; 48];
	stack[0] = StackFrame {
		log_size: log_half,
		origin: [0, 0],
		direction: [1, 0],
		entry_origin: false,
	};
	stack[1] = StackFrame {
		log_size: log_half,
		origin: [end, 0],
		direction: [0, 1],
		entry_origin: false,
	};
	stack[2] = StackFrame {
		log_size: log_half,
		origin: [end, end],
		direction: [neg1, 0],
		entry_origin: false,
	};
	stack[3] = StackFrame {
		log_size: log_half,
		origin: [0, end],
		direction: [0, neg1],
		entry_origin: false,
	};
	let mut sp = 4usize;

	while sp > 0 {
		sp -= 1;
		let frame = stack[sp];
		let [x, y] = frame.origin;
		let [ux, uy] = frame.direction;
		let [vx, vy] = [uy.wrapping_neg(), ux];

		let lh = frame.log_size - 1;
		let h: u16 = 1 << lh;
		let e: u16 = (1 << frame.log_size) - 1;

		let mx = x.wrapping_add(ux.wrapping_add(vx).wrapping_mul(h));
		let my = y.wrapping_add(uy.wrapping_add(vy).wrapping_mul(h));
		let ex = x.wrapping_add(ux.wrapping_add(vx).wrapping_mul(e));
		let ey = y.wrapping_add(uy.wrapping_add(vy).wrapping_mul(e));

		let p0 = packer.pack(&[
			mx.wrapping_sub(ux).wrapping_sub(vx),
			my.wrapping_sub(uy).wrapping_sub(vy),
		]);
		let p1 = packer.pack(&[mx.wrapping_sub(ux), my.wrapping_sub(uy)]);
		let p2 = packer.pack(&[mx.wrapping_sub(vx), my.wrapping_sub(vy)]);
		let p3 = packer.pack(&[mx, my]);

		if frame.entry_origin {
			parent[p1 as usize] = p0;
			parent[p2 as usize] = p0;
			parent[p3 as usize] = p1;
		} else {
			parent[p0 as usize] = p1;
			parent[p1 as usize] = p3;
			parent[p2 as usize] = p0;
		}

		if lh > 0 {
			stack[sp] = StackFrame {
				log_size: lh,
				origin: [x, y],
				direction: [ux, uy],
				entry_origin: frame.entry_origin,
			};
			stack[sp + 1] = StackFrame {
				log_size: lh,
				origin: [
					x.wrapping_add(ux.wrapping_mul(e)),
					y.wrapping_add(uy.wrapping_mul(e)),
				],
				direction: [vx, vy],
				entry_origin: false,
			};
			stack[sp + 2] = StackFrame {
				log_size: lh,
				origin: [ex, ey],
				direction: [ux.wrapping_neg(), uy.wrapping_neg()],
				entry_origin: !frame.entry_origin,
			};
			stack[sp + 3] = StackFrame {
				log_size: lh,
				origin: [
					x.wrapping_add(vx.wrapping_mul(e)),
					y.wrapping_add(vy.wrapping_mul(e)),
				],
				direction: [vx.wrapping_neg(), vy.wrapping_neg()],
				entry_origin: false,
			};
			sp += 4;
		}
	}

	Tree { parent, root }
}
