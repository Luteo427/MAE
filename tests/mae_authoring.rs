use mae::*;
use std::io::{Read, Write};
use tempfile::tempdir;

fn hierarchy() -> Project {
    let mut p = Project::demo();
    let mut top = Event::new("Root".into());
    top.bank = "Scene".into();
    top.children.push(EventRegion::new(1, 0.01, 0.03));
    let mut middle = Event::new("Layer".into());
    middle.owner = Some(2);
    middle.children.push(EventRegion::new(0, 0., 0.03));
    p.events.push(middle);
    p.events.push(top);
    p
}

#[test]
fn nested_and_shared_events_survive_selected_bank_build() -> Result<()> {
    let p = hierarchy();
    let bank = Bank::compile_group(&p, "Scene")?;
    let dir = tempdir()?;
    let path = dir.path().join("scene.maebank");
    bank.save(&path)?;
    let loaded = Bank::load_async(path).join().unwrap()?;
    assert_eq!(loaded.project.events.len(), 3);
    assert!(loaded.event("Layer").is_err());
    let (mut voice, _) = Instance::start(&loaded, loaded.event("Root")?, 1)?;
    assert!(voice.by_ref().take(960).all(|s| s == 0.));
    assert!(voice.by_ref().take(1920).any(|s| s.abs() > 0.05));
    voice.seek(0.1);
    assert!(voice.take(100).all(|s| s == 0.));
    Ok(())
}
#[test]
fn parent_uses_named_condition_to_gate_a_nested_event() -> Result<()> {
    let mut project = hierarchy();
    let root = &mut project.events[2];
    root.parameters.push(Parameter {
        name: "Layer enabled".into(),
        kind: ParameterKind::Discrete(2),
        global: false,
        initial: 0.,
    });
    root.children[0].condition_axis = 1;
    root.children[0].min_parameter = 0.5;
    let bank = Bank::compile_group(&project, "Scene")?;
    let (mut voice, controls) = Instance::start(&bank, bank.event("Root")?, 1)?;
    controls.set_parameter(1.);
    assert!(voice.by_ref().take(1440).all(|s| s == 0.));
    controls.set_named("Layer enabled", 1.)?;
    assert!(voice.take(960).any(|s| s.abs() > 0.05));
    Ok(())
}

#[test]
fn dependency_remapping_works_when_ids_move() -> Result<()> {
    let mut p = hierarchy();
    p.events[0].bank = "FX".into();
    p.events[1].children.clear();
    let b = Bank::compile_group(&p, "Scene")?;
    assert_eq!(b.project.events.len(), 2);
    assert_eq!(b.project.events[0].owner, Some(1));
    assert_eq!(b.project.events[1].children[0].event, 0);
    Ok(())
}
#[test]
fn cycles_and_foreign_private_children_are_rejected() {
    let mut p = hierarchy();
    p.events[0].children.push(EventRegion::new(2, 0., 1.));
    assert!(p.validate().is_err());
    p.events[0].children[0].event = 1;
    assert!(p.validate().is_err());
}
#[test]
fn parameter_types_curve_and_lfo_change_rendered_audio() -> Result<()> {
    let mut p = Project::demo();
    p.events[0].parameter_kind =
        ParameterKind::Labeled(vec!["Idle".into(), "Run".into(), "Fly".into()]);
    let c = &mut p.events[0].tracks[0].clips[0];
    c.curve = vec![
        CurvePoint { x: 0., gain: 0. },
        CurvePoint { x: 0.5, gain: 0.8 },
        CurvePoint { x: 1., gain: 1. },
    ];
    assert!((c.parameter_gain(0.25) - 0.4).abs() < 0.00001);
    let b = Bank::compile(&p)?;
    let (mut v, ctl) = Instance::start(&b, 0, 1)?;
    assert!(v.by_ref().take(200).all(|s| s == 0.));
    ctl.set_label("Run")?;
    assert_eq!(ctl.parameter(), 0.5);
    assert!(ctl.set_label("unknown").is_err());
    assert!(v.take(1000).any(|s| s.abs() > 0.01));
    p.events[0].tracks[0].clips[0].lfo = Some(Modulation { hz: 20., depth: 1. });
    let (a, c1) = Instance::start(&b, 0, 1)?;
    let (v, c2) = Instance::start(&Bank::compile(&p)?, 0, 1)?;
    c1.set_label("Fly")?;
    c2.set_label("Fly")?;
    assert!(a.zip(v).take(3000).any(|(x, y)| (x - y).abs() > 0.05));
    assert_eq!(ParameterKind::Discrete(5).normalized(0.61), 0.5);
    Ok(())
}
#[test]
fn localized_programmer_key_uses_banked_translation() -> Result<()> {
    let mut p = Project::demo();
    let c = &mut p.events[0].tracks[0].clips[0];
    c.dialogue_key = "Door".into();
    p.translations = vec![Translation {
        key: "Door".into(),
        asset: 1,
        locale: "ru".into(),
    }];
    let b = Bank::compile_group(&p, "Main")?;
    let dir = tempdir()?;
    let path = dir.path().join("lines.maebank");
    b.save(&path)?;
    let b = Bank::load(&path)?;
    let (a, _) = Instance::start_dialogue(&b, 0, 1, "ru", Some("Door"))?;
    let (v, _) = Instance::start(&b, 0, 1)?;
    assert!(a.zip(v).take(2000).any(|(x, y)| (x - y).abs() > 0.02));
    assert!(Instance::start_dialogue(&b, 0, 1, "ru", Some("Missing")).is_err());
    Ok(())
}
#[test]
fn reads_v1_and_rejects_damaged_compressed_banks() -> Result<()> {
    let dir = tempdir()?;
    let file = dir.path().join("packed");
    Bank::compile(&Project::demo())?.save(&file)?;
    let data = std::fs::read(&file)?;
    assert_eq!(&data[..8], b"MAEBANK2");
    let legacy = dir.path().join("legacy");
    let mut out = std::fs::File::create(&legacy)?;
    out.write_all(b"MAEBANK1")?;
    let mut body = vec![];
    flate2::read::GzDecoder::new(&data[8..]).read_to_end(&mut body)?;
    out.write_all(&body)?;
    drop(out);
    assert!(data.len() < body.len());
    Bank::load(&legacy)?;
    std::fs::write(&file, &data[..data.len() - 1])?;
    assert!(Bank::load(&file).is_err());
    Ok(())
}
#[test]
fn shared_limiter_receives_the_sum_and_send_reaches_return() -> Result<()> {
    let mut p = Project::empty();
    p.master = 1.;
    p.buses.push(Bus::new("Return"));
    p.buses[0].effects.push(Effect::Limiter(0.25));
    p.buses[0].sends.push(BusSend { bus: 1, gain: 0.5 });
    let mut graph = SignalGraph::new(&p)?;
    let mut output = [0.; 2];
    for _ in 0..64 {
        graph.add(0, [0.2; 2]);
        graph.add(0, [0.2; 2]);
        output = graph.finish_frame()
    }
    assert!((output[0] - 0.375).abs() < 0.0001);
    p.buses[0].sends.clear();
    p.buses[0].output = Some(1);
    p.buses[1].gain = 0.1;
    let mut graph = SignalGraph::new(&p)?;
    for _ in 0..64 {
        graph.add(0, [0.6; 2]);
        output = graph.finish_frame()
    }
    assert!((output[0] - 0.025).abs() < 0.0001);
    p.buses[1].sends.push(BusSend { bus: 0, gain: 1. });
    assert!(p.validate().is_err());
    Ok(())
}
#[test]
fn streaming_bank_renders_identical_audio_with_file_backed_samples() -> Result<()> {
    let mut p = Project::demo();
    p.stream_bank = true;
    let original = Bank::compile(&p)?;
    let dir = tempdir()?;
    let path = dir.path().join("stream.maebank");
    original.save(&path)?;
    let b = Bank::load(&path)?;
    assert_eq!(b.samples[0].frames.is_file_backed(), cfg!(windows));
    let a = Instance::start(&original, 0, 9)?.0;
    let v = Instance::start(&b, 0, 9)?.0;
    assert!(a.eq(v));
    drop(b);
    let file = std::fs::OpenOptions::new().write(true).open(&path)?;
    file.set_len(4000)?;
    drop(file);
    assert!(Bank::load(&path).is_err());
    Ok(())
}
#[test]
fn parameter_sheet_triggers_after_timeline_and_releases() -> Result<()> {
    let mut p = Project::demo();
    let event = &mut p.events[0];
    event.tracks.truncate(1);
    event.length = 0.01;
    event.persistent = true;
    let clips = &mut event.tracks[0].clips;
    clips.truncate(1);
    let c = &mut clips[0];
    c.sheet = Sheet::Parameter;
    c.min_parameter = 0.5;
    c.repeat_sample = true;
    c.fade_in = 0.;
    c.fade_out = 0.;
    c.envelope = Some(Envelope {
        attack: 0.001,
        hold: 0.002,
        decay: 0.003,
        sustain: 0.5,
        release: 0.02,
    });
    let (mut voice, ctrl) = Instance::start(&Bank::compile(&p)?, 0, 1)?;
    assert!(voice.by_ref().take(5000).all(|s| s == 0.));
    ctrl.set_parameter(1.);
    assert!(voice.by_ref().take(1500).any(|s| s.abs() > 0.05));
    ctrl.release();
    let tail = voice.collect::<Vec<_>>();
    assert!(tail.len() >= 1900 && tail.len() <= 1921 && tail.iter().any(|v| v.abs() > 0.0001));
    Ok(())
}
#[test]
fn action_instrument_uses_elapsed_time_and_spatial_velocity_changes_pitch() -> Result<()> {
    let mut p = Project::demo();
    let e = &mut p.events[0];
    e.tracks.truncate(1);
    e.tracks[0].clips.truncate(1);
    let c = &mut e.tracks[0].clips[0];
    c.sheet = Sheet::Action;
    c.start = 0.01;
    c.fade_in = 0.;
    let b = Bank::compile(&p)?;
    let (mut a, ctl) = Instance::start(&b, 0, 4)?;
    a.seek(2.);
    assert!(a.by_ref().take(960).all(|v| v == 0.));
    let mut listener = Listener::default();
    let source = Body {
        position: [0., 0., 1.],
        velocity: [0., 0., -50.],
    };
    ctl.set_world(source, listener)?;
    let (buf, _) = Instance::start(&b, 0, 4)?;
    let neutral = buf.skip(960);
    assert!(a.zip(neutral).take(1000).any(|(x, y)| (x - y).abs() > 0.1));
    listener.up = listener.forward;
    assert!(ctl.set_world(source, listener).is_err());
    Ok(())
}
#[test]
fn scatter_is_seeded_and_continues_after_original_sample_ends() -> Result<()> {
    let mut p = Project::demo();
    p.events[0].tracks.truncate(1);
    p.events[0].tracks[0].clips.truncate(1);
    let c = &mut p.events[0].tracks[0].clips[0];
    c.length = 3.;
    c.choices.push(1);
    c.scatter = Some(Scatter::default());
    let b = Bank::compile(&p)?;
    let a = Instance::start(&b, 0, 17)?.0;
    let v = Instance::start(&b, 0, 17)?.0;
    assert!(a.take(24000).eq(v.take(24000)));
    let mut v = Instance::start(&b, 0, 19)?.0;
    v.seek(2.2);
    assert!(v.take(4800).any(|s| s.abs() > 0.05));
    Ok(())
}
#[test]
fn independent_axes_survive_bank_and_control_separate_channels() -> Result<()> {
    let mut p = Project::demo();
    let e = &mut p.events[0];
    e.tracks.truncate(1);
    e.tracks[0].clips.truncate(1);
    e.parameters = vec![
        Parameter {
            name: "Surface".into(),
            kind: ParameterKind::Labeled(vec!["Grass".into(), "Stone".into()]),
            initial: 0.,
            global: false,
        },
        Parameter {
            name: "Rain".into(),
            kind: ParameterKind::Continuous,
            initial: 0.,
            global: false,
        },
    ];
    let left = &mut e.tracks[0].clips[0];
    left.condition_axis = 1;
    left.min_parameter = 0.5;
    left.pan = -1.;
    let mut right = Clip::new(0, 0., 0.6);
    right.gain_axis = 2;
    right.pan = 1.;
    right.curve = vec![
        CurvePoint { x: 0., gain: 0. },
        CurvePoint { x: 1., gain: 1. },
    ];
    e.tracks[0].clips.push(right);
    let dir = tempdir()?;
    let path = dir.path().join("scene");
    Bank::compile_group(&p, "Main")?.save(&path)?;
    let b = Bank::load(&path)?;
    let (mut v, ctl) = Instance::start(&b, 0, 1)?;
    let (_, other) = Instance::start(&b, 0, 1)?;
    let levels = |v: &mut Instance| {
        let mut peak = [0.0f32; 2];
        for _ in 0..2000 {
            for q in &mut peak {
                *q = q.max(v.next().unwrap().abs())
            }
        }
        peak
    };
    assert_eq!(levels(&mut v), [0.; 2]);
    ctl.set_named_label("Surface", "Stone")?;
    let a = levels(&mut v);
    assert!(a[0] > 0.05 && a[1] == 0.);
    ctl.set_named("Rain", 1.)?;
    let a = levels(&mut v);
    assert!(a[0] > 0.05 && a[1] > 0.05);
    assert_eq!(other.named("Rain")?, 0.);
    assert!(ctl.set_named("Unknown", 1.).is_err());
    p.events[0].parameters[0].name = "Rain".into();
    assert!(p.validate().is_err());
    Ok(())
}

#[test]
fn keyed_compression_and_equalizer_keep_channels_separate() -> Result<()> {
    let mut p = Project::empty();
    p.master = 1.;
    p.buses.push(Bus::new("Key"));
    p.buses[0].effects.push(Effect::Compressor {
        threshold: 0.1,
        ratio: 8.,
        attack_ms: 1.,
        release_ms: 10.,
        sidechain: Some(1),
    });
    let mut g = SignalGraph::new(&p)?;
    let mut f = [0.; 2];
    for _ in 0..4800 {
        g.add(0, [0.5, 0.]);
        g.add(1, [0., 0.8]);
        f = g.finish_frame()
    }
    assert!(f[0] < 0.1 && f[1] > 0.79);
    for _ in 0..4800 {
        g.add(0, [0.5, 0.]);
        f = g.finish_frame()
    }
    assert!(f[0] > 0.49 && f[1] < 0.001);
    p.buses[1].output = Some(0);
    assert!(p.validate().is_ok());
    p.buses[0].output = Some(1);
    assert!(p.validate().is_err());
    p.buses[0].output = None;
    p.buses[0].effects = vec![Effect::ThreeEq {
        low: 0.,
        mid: 1.,
        high: 1.,
    }];
    let mut g = SignalGraph::new(&p)?;
    for _ in 0..4800 {
        g.add(0, [0.5, 0.]);
        f = g.finish_frame()
    }
    assert!(f[0].abs() < 0.00001 && f[1] == 0.);
    Ok(())
}
