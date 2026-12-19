use mae::*;
use std::fs;
use tempfile::tempdir;

#[test]
fn portable_bank_preserves_audio_after_source_is_removed() -> Result<()> {
    let dir = tempdir()?;
    let wave = dir.path().join("import.wav");
    let mut w = hound::WavWriter::create(
        &wave,
        hound::WavSpec {
            channels: 1,
            sample_rate: 24000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for i in 0..2400 {
        w.write_sample(if i % 20 < 10 { 16000i16 } else { -16000 })?
    }
    w.finalize()?;
    let mut p = Project::empty();
    p.assets.push(Asset::Wave(wave.clone()));
    p.events[0].length = 0.1;
    p.events[0].tracks[0].clips.push(Clip::new(0, 0., 0.1));
    let path = dir.path().join("portable.mae");
    p.save(&path)?;
    assert!(!fs::read_to_string(&path)?.contains(&*dir.path().display().to_string()));
    let bank = Bank::compile(&Project::load(&path)?)?;
    let file = dir.path().join("portable.maebank");
    bank.save(&file)?;
    fs::remove_file(wave)?;
    let loaded = Bank::load(&file)?;
    let (source, _) = Instance::start(&loaded, 0, 1)?;
    let pcm: Vec<_> = source.collect();
    assert_eq!(pcm.len(), 9600);
    assert!(pcm.iter().any(|v| v.abs() > 0.1));
    let output = dir.path().join("out.wav");
    render(&loaded, 0, &output, None)?;
    let audio = hound::WavReader::open(output)?;
    assert_eq!(audio.duration(), 4800);
    assert_eq!(audio.spec().channels, 2);
    Ok(())
}
#[test]
fn named_banks_remap_variations_and_remove_unused_assets() -> Result<()> {
    let mut p = Project::demo();
    let mut e = Event::new("FX/Two".into());
    e.bank = "FX".into();
    e.tracks[0].clips.push(Clip::new(1, 0., 1.));
    p.events.push(e);
    let b = Bank::compile_group(&p, "FX")?;
    assert_eq!(b.samples.len(), 1);
    assert_eq!(b.event("event:/FX/Two")?, 0);
    assert!(b.event("Music/First light").is_err());
    assert_eq!(b.project.events[0].tracks[0].clips[0].choices, [0]);
    assert!(
        Instance::start(&b, 0, 0)?
            .0
            .take(2400)
            .any(|s| s.abs() > 0.05)
    );
    Ok(())
}
#[test]
fn live_parameter_spatial_position_and_mix_control_audio() -> Result<()> {
    let mut p = Project::demo();
    p.events[0].tracks[0].clips[0].min_parameter = 0.5;
    let (mut s, c) = Instance::start(&Bank::compile(&p)?, 0, 1)?;
    assert!(s.by_ref().take(200).all(|x| x == 0.));
    c.set_parameter(0.8);
    c.set_position(1., 0., 0.);
    let samples = s.by_ref().take(2000).collect::<Vec<_>>();
    assert!(samples.as_chunks::<2>().0.iter().all(|v| v[0] == 0.));
    assert!(samples.iter().any(|v| v.abs() > 0.05));
    c.set_mix(0., 1200., 0.);
    assert!(s.take(100).all(|v| v == 0.));
    Ok(())
}
#[test]
fn snapshot_and_vca_restore_levels_without_renaming_bus() -> Result<()> {
    let mut p = Project::demo();
    p.vcas.push(Vca {
        name: "All music".into(),
        members: vec![1],
        gain: 0.5,
    });
    p.capture("Soft".into());
    p.buses[1].name = "Score".into();
    p.master = 0.;
    p.buses[1].mute = true;
    p.vcas[0].gain = 0.;
    p.recall(0)?;
    assert_eq!(p.bus_gain(1), 0.4);
    assert_eq!(p.buses[1].name, "Score");
    Ok(())
}
#[test]
fn conditional_marker_loops_then_exits_when_parameter_changes() -> Result<()> {
    let mut p = Project::demo();
    p.events[0].length = 0.1;
    p.events[0].parameters.push(Parameter {
        name: "Loop".into(),
        kind: ParameterKind::Continuous,
        global: false,
        initial: 0.,
    });
    p.events[0].transitions.push(Transition {
        condition_axis: 1,
        at: 0.05,
        target: 0.,
        min_parameter: 0.5,
        max_parameter: 1.,
    });
    let (mut s, c) = Instance::start(&Bank::compile(&p)?, 0, 1)?;
    c.set_named("Loop", 1.)?;
    assert_eq!(s.by_ref().take(24000).count(), 24000);
    c.set_named("Loop", 0.)?;
    let n = s.count();
    assert!(n > 0 && n <= 9600);
    Ok(())
}
#[test]
fn invalid_authoring_data_and_truncated_banks_return_errors() -> Result<()> {
    let mut p = Project::demo();
    p.events[0].bus = 999;
    assert!(Bank::compile(&p).is_err());
    let dir = tempdir()?;
    let path = dir.path().join("bad");
    let b = Bank::compile(&Project::demo())?;
    b.save(&path)?;
    let file = fs::OpenOptions::new().write(true).open(&path)?;
    file.set_len(50)?;
    drop(file);
    assert!(Bank::load(&path).is_err());
    Ok(())
}
