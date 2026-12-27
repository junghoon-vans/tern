use stencil_harness::{Session, Viewport};
use stencil_window::Json;
use tern::view::Tern;

fn run(session: &mut Session<Tern>, line: &str) -> Json {
	session
		.control(line)
		.0
		.unwrap_or_else(|err| panic!("{line}: {err}"))
		.unwrap_or(Json::Null)
}

fn boot() -> Session<Tern> {
	let name = "phone-pip-pull";
	let mut session = Session::<Tern>::new(Vec::new()).expect("a GPU");
	let viewport = Viewport { width: 390.0, height: 844.0, scale: 3.0 };
	session
		.open(name, std::env::temp_dir().join(format!("stencil-{name}")), viewport, false, "")
		.expect("Tern boots");
	for cmd in [
		"split right",
		"focus left",
		"file fixture mdlong",
		"file wait",
		"pip float tr",
		"phone on",
		"wait 700",
	] {
		run(&mut session, cmd);
	}
	session
}

fn tab_center(session: &mut Session<Tern>) -> (f64, f64) {
	let dump = run(session, "dump .tn-pip-tab");
	let rect = &dump["elements"][0]["rect"];
	let [x, y, w, h]: [f64; 4] =
		std::array::from_fn(|i| rect[i].as_f64().expect("the stashed tab bounds"));
	(x + w / 2.0, y + h / 2.0)
}

fn touch(session: &mut Session<Tern>, phase: &str, x: f64, y: f64) {
	run(session, &format!("touch {phase} 1 {x:.0} {y:.0}"));
}

#[test]
fn phone_pip_edge_tab_restores_by_pull_or_tap() {
	let mut session = boot();
	for (side, inward) in [("left", 1.0), ("right", -1.0)] {
		run(&mut session, &format!("pip stash {side}"));
		let (x, y) = tab_center(&mut session);
		for (dx, dy) in [(0.0, 70.0), (inward * 15.0, 0.0)] {
			touch(&mut session, "down", x, y);
			touch(&mut session, "move", x + dx, y + dy);
			touch(&mut session, "up", x + dx, y + dy);
			assert_eq!(run(&mut session, "state")["pips"][0]["stashed"], side);
		}
		// The host may send the travel only on the final release.
		touch(&mut session, "down", x, y);
		touch(&mut session, "up", x, y + 20.0);
		assert_eq!(run(&mut session, "state")["pips"][0]["stashed"], side);

		touch(&mut session, "down", x, y);
		touch(&mut session, "move", x + inward * 70.0, y);
		assert_eq!(run(&mut session, "state")["pips"][0]["stashed"], side);
		let armed = run(&mut session, "dump .tn-pip-tab.pull-armed");
		assert_eq!(armed["elements"].as_array().expect("edge tabs").len(), 1);
		run(&mut session, "touch cancel 1");
		assert_eq!(run(&mut session, "state")["pips"][0]["stashed"], side);
		let canceled = run(&mut session, "dump .tn-pip-tab.pull-armed");
		assert_eq!(canceled["elements"].as_array().map(Vec::len), Some(0));

		touch(&mut session, "down", x, y);
		run(&mut session, "wait 950");
		touch(&mut session, "move", x + inward * 70.0, y);
		touch(&mut session, "up", x + inward * 70.0, y);
		assert!(
			run(&mut session, "state")["pips"][0]["stashed"].is_null(),
			"inward swipe from {side} restores the card"
		);
	}

	run(&mut session, "pip stash right");
	let (x, y) = tab_center(&mut session);
	touch(&mut session, "down", x, y);
	touch(&mut session, "up", x, y);
	assert!(
		run(&mut session, "state")["pips"][0]["stashed"].is_null(),
		"tap still restores the card"
	);
}
