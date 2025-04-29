mod common;

use common::{job_file, run};
use notchwright::cli;

const ASH: &str = r#"
name = "Ash over the drive"

[tree]
species = "ash"
dbh = "550 mm"
height = "18 m"
lean = "2 deg"
lean_bearing = 270

[fell]
bearing = 90

[rig]
rope = "db16"
point = "12 m"
cuts = ["15.5 m", "13 m"]
"#;

#[test]
fn the_job_sheet() {
    let path = job_file("ash-report.toml", ASH);
    let r = run(&["report", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::FINDINGS, "{}{}", r.out, r.err);
    for want in [
        "# Ash over the drive\n",
        "## Tree\n",
        "| species | ash |",
        "## Felling towards 090 E\n",
        "- open face notch ",
        "- back cut level with the apex",
        "wedge",
        "## Takedown\n",
        "| piece | mass | drop | peak | rigging point | |",
        "| 15.5 to 18.0 m |",
        "**too much**",
        "## To look at before work starts\n",
        "- 2 of 2 pieces are more than the rig can take",
    ] {
        assert!(r.out.contains(want), "{want:?} not in\n{}", r.out);
    }
}

#[test]
fn a_sheet_with_nothing_to_look_at() {
    let path = job_file("birch-report.toml", "name = \"Birch\"\n[tree]\nspecies = \"birch\"\ndbh = \"300 mm\"\nheight = \"14 m\"\n[fell]\nbearing = 0\n");
    let r = run(&["report", path.to_str().unwrap()]);
    assert_eq!(r.code, cli::OK, "{}{}", r.out, r.err);
    assert!(
        r.out
            .contains("## To look at before work starts\n\nNothing.\n"),
        "{}",
        r.out
    );
    assert!(!r.out.contains("## Takedown"));
    let file = path.with_extension("md");
    let w = run(&[
        "report",
        path.to_str().unwrap(),
        "-o",
        file.to_str().unwrap(),
    ]);
    assert_eq!(w.code, cli::OK);
    assert!(std::fs::read_to_string(&file)
        .unwrap()
        .starts_with("# Birch\n"));
}
