use super::*;

fn group(time: f64, count: u64, size: f64) -> Value {
    json!({ "time": time, "count": count, "offset": [0, 0], "velocity": [0, -40], "size": size, "life": 2,
        "rotation": 0, "spin": 0, "frame": 0, "color": [1, 1, 1], "alpha": 1, "random": 0.5,
        "depth": 0, "depth_speed": 0 })
}

fn counts(p: &Project) -> Vec<(f64, u64, f64)> {
    let listed = handles(p)["births"][0]["groups"].as_array().cloned().unwrap_or_default();
    listed
        .iter()
        .map(|g| (g["time"].as_f64().unwrap(), g["count"].as_u64().unwrap(), g["size"].as_f64().unwrap()))
        .collect()
}

#[test]
fn groups_of_births_are_written_in_time_order_and_read_back_as_the_same_groups() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let rows = json!([group(1.5, 2, 4.0), group(0.0, 3, 6.0), group(1.5, 1, 8.0)]);
    edit(&mut p, "births", json!({ "emitter": 0, "rows": rows })).unwrap();
    let b = &system(&p)["emitters"][0]["births"];
    assert_eq!(b["time"], json!([0.0, 0.0, 0.0, 1.5, 1.5, 1.5]));
    assert_eq!(b["size"], json!([6.0, 6.0, 6.0, 4.0, 4.0, 8.0]));
    assert_eq!(system(&p)["emitters"][0]["rate"], json!(0.0));
    assert_eq!(counts(&p), vec![(0.0, 3, 6.0), (1.5, 2, 4.0), (1.5, 1, 8.0)]);
    edit(&mut p, "births", json!({ "emitter": 0, "end": "repeat", "period": 4 })).unwrap();
    edit(&mut p, "births", json!({ "emitter": 0, "rows": [group(0.0, 1, 5.0)] })).unwrap();
    let b = &system(&p)["emitters"][0]["births"];
    assert_eq!(
        (b["end"].clone(), b["period"].clone()),
        (json!("repeat"), json!(4.0)),
        "new rows keep how it ends"
    );
}

#[test]
fn an_imported_table_with_different_rows_reads_as_one_birth_a_group() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let head = "time,offset_x,offset_y,velocity_x,velocity_y,size,life,rotation,spin,frame,red,green,blue,alpha,random,depth,depth_speed";
    let rows = [
        head,
        "0,1,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0",
        "0,2,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0",
        "0,2,0,0,0,4,1,0,0,0,1,1,1,1,0,0,0",
    ];
    std::fs::write(p.dir.join("t.csv"), rows.join("\n")).unwrap();
    edit(&mut p, "births", json!({ "emitter": 0, "file": "t.csv" })).unwrap();
    assert_eq!(counts(&p), vec![(0.0, 1, 4.0), (0.0, 2, 4.0)]);
}

#[test]
fn a_group_without_a_count_or_a_value_or_with_too_many_births_is_refused() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let kept = p.doc.clone();
    let mut bare = group(0.0, 1, 4.0);
    bare.as_object_mut().unwrap().remove("life");
    let wrong = [
        json!([group(0.0, 0, 4.0)]),
        json!([bare]),
        json!([group(0.0, 16_000, 4.0), group(1.0, 1_000, 4.0)]),
        json!([]),
    ];
    for rows in wrong {
        assert!(edit(&mut p, "births", json!({ "emitter": 0, "rows": rows })).is_err(), "{rows}");
        assert_eq!(p.doc, kept);
    }
}

#[test]
fn groups_in_depth_need_perspective_and_turning_it_off_lays_them_flat() {
    let root = tempfile::tempdir().unwrap();
    let mut p = project(&root);
    edit(&mut p, "shape", json!({ "emitter": 0, "shape": { "point": [960, 100] } })).unwrap();
    let mut deep = group(0.0, 2, 4.0);
    (deep["depth"], deep["depth_speed"]) = (json!(-250), json!(30));
    let kept = p.doc.clone();
    assert!(edit(&mut p, "births", json!({ "emitter": 0, "rows": [deep.clone()] })).is_err());
    assert_eq!(p.doc, kept);
    edit(&mut p, "perspective", json!({ "focal": 500, "near": 5, "drag": "plane" })).unwrap();
    edit(&mut p, "births", json!({ "emitter": 0, "rows": [deep, group(1.0, 1, 4.0)] })).unwrap();
    let b = &system(&p)["emitters"][0]["births"];
    assert_eq!(
        (b["depth"].clone(), b["depth_speed"].clone()),
        (json!([-250.0, -250.0, 0.0]), json!([30.0, 30.0, 0.0]))
    );
    let listed = &handles(&p)["births"][0]["groups"][0];
    assert_eq!((listed["depth"].clone(), listed["count"].clone()), (json!(-250.0), json!(2)));
    edit(&mut p, "perspective", json!({ "off": true })).unwrap();
    let b = &system(&p)["emitters"][0]["births"];
    assert_eq!(
        (b["depth"].clone(), b["depth_speed"].clone()),
        (json!([0.0, 0.0, 0.0]), json!([0.0, 0.0, 0.0]))
    );
}
