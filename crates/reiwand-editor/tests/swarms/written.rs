use super::*;

const HEAD: &str = "time,offset_x,offset_y,velocity_x,velocity_y,size,life,rotation,spin,frame,red,green,blue,alpha,random,depth,depth_speed";

#[test]
fn births_come_from_a_table_file_are_undone_and_taken_off() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let rows = [
        HEAD,
        "0,10,0,0,-20,6,3,0,0,0,1,0.5,0.25,1,0.1,0,0",
        "0.5,-10,5,5,-30,4,2,45,10,0,1,1,1,0.5,0.9,0,0",
    ];
    std::fs::write(p.dir.join("sparks.csv"), rows.join("\n")).unwrap();
    let before = p.doc.clone();
    edit(&mut p, "births", json!({ "emitter": 0, "file": "sparks.csv", "end": "repeat", "period": 2 }))
        .unwrap();
    let e = &system(&p)["emitters"][0];
    assert_eq!(e["births"]["time"], json!([0.0, 0.5]));
    assert_eq!(e["births"]["offset"], json!([[10.0, 0.0], [-10.0, 5.0]]));
    assert_eq!(e["births"]["color"][0], json!([1.0, 0.5, 0.25]));
    assert_eq!((e["births"]["end"].clone(), e["rate"].clone()), (json!("repeat"), json!(0.0)));
    undone(&mut p, &before);
    edit(&mut p, "births", json!({ "emitter": 0 })).unwrap();
    assert_eq!(system(&p)["emitters"][0]["births"], json!("engine"));
}

#[test]
fn a_table_file_missing_a_column_or_a_number_is_refused_and_changes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let kept = p.doc.clone();
    let short = HEAD.replace(",random", "");
    std::fs::write(p.dir.join("short.csv"), format!("{short}\n0,0,0,0,0,4,1,0,0,0,1,1,1,1")).unwrap();
    std::fs::write(p.dir.join("word.csv"), format!("{HEAD}\n0,0,0,0,0,big,1,0,0,0,1,1,1,1,0,0,0")).unwrap();
    for file in ["short.csv", "word.csv", "none.csv"] {
        assert!(edit(&mut p, "births", json!({ "emitter": 0, "file": file })).is_err(), "{file}");
        assert_eq!(p.doc, kept);
    }
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": "edge" })).unwrap();
    std::fs::write(p.dir.join("good.csv"), format!("{HEAD}\n0,0,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0")).unwrap();
    assert!(edit(&mut p, "births", json!({ "emitter": 0, "file": "good.csv" })).is_err(), "only at a point");
}

#[test]
fn a_table_already_written_changes_how_it_ends_without_its_file() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    assert!(
        edit(&mut p, "births", json!({ "emitter": 0, "end": "repeat", "period": 2 })).is_err(),
        "no table yet"
    );
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    std::fs::write(
        p.dir.join("t.csv"),
        format!("{HEAD}\n0,0,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0\n1,0,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0"),
    )
    .unwrap();
    edit(&mut p, "births", json!({ "emitter": 0, "file": "t.csv" })).unwrap();
    edit(&mut p, "births", json!({ "emitter": 0, "end": "repeat", "period": 3 })).unwrap();
    let b = &system(&p)["emitters"][0]["births"];
    assert_eq!(
        (b["end"].clone(), b["period"].clone(), b["time"].clone()),
        (json!("repeat"), json!(3.0), json!([0.0, 1.0]))
    );
    assert!(
        edit(&mut p, "births", json!({ "emitter": 0, "end": "repeat", "period": 0.5 })).is_err(),
        "shorter than the table"
    );
    edit(&mut p, "births", json!({ "emitter": 0, "end": "stop" })).unwrap();
    assert_eq!(system(&p)["emitters"][0]["births"]["period"], json!(0.0));
}
