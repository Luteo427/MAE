use super::*;
use std::{
    fs::File,
    io::{BufReader, BufWriter, Read},
    sync::Arc,
};
const PACKED: &[u8; 8] = b"MAEBANK2";
const HEADER: &[u8; 8] = b"MAEBANK1";
pub struct Sample {
    pub rate: u32,
    pub frames: Frames,
}
impl Sample {
    pub fn from_asset(asset: &Asset) -> Result<Self> {
        match asset {
            Asset::Tone { hz, .. } => Ok(Self {
                rate: RATE,
                frames: (0..RATE * 2)
                    .map(|i| {
                        let t = i as f32 / RATE as f32;
                        let angle = std::f32::consts::TAU * hz * t;
                        let y = (angle.sin() + 0.18 * (angle * 2.).sin()) * 0.55 * (-2.3 * t).exp();
                        [y, y]
                    })
                    .collect(),
            }),
            Asset::Wave(path)
                if path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
                    s.eq_ignore_ascii_case("ogg") || s.eq_ignore_ascii_case("mp3")
                }) =>
            {
                use rodio::Source;
                let decoder = rodio::Decoder::new(BufReader::new(File::open(path)?))?;
                let rate = decoder.sample_rate();
                let channels = decoder.channels();
                if !(1..=2).contains(&channels) {
                    return Err("Expected mono or stereo audio".into());
                }
                let mut pcm = decoder.convert_samples::<f32>();
                let mut frames = Vec::new();
                while let Some(left) = pcm.next() {
                    let right = if channels == 2 {
                        pcm.next().ok_or("Incomplete stereo frame")?
                    } else {
                        left
                    };
                    frames.push([left, right])
                }
                if frames.is_empty() {
                    return Err("Empty audio stream".into());
                }
                Ok(Self {
                    rate,
                    frames: frames.into(),
                })
            }
            Asset::Wave(path) => {
                let mut wav =
                    hound::WavReader::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
                let spec = wav.spec();
                if !(1..=2).contains(&spec.channels) || !(1..=384000).contains(&spec.sample_rate) {
                    return Err("Expected mono or stereo WAV".into());
                }
                let channels = spec.channels as usize;
                let values: Vec<f32> = match spec.sample_format {
                    hound::SampleFormat::Float => wav
                        .samples::<f32>()
                        .collect::<std::result::Result<_, _>>()?,
                    hound::SampleFormat::Int => {
                        let scale = 2f32.powi(spec.bits_per_sample as i32 - 1);
                        wav.samples::<i32>()
                            .map(|x| x.map(|v| v as f32 / scale))
                            .collect::<std::result::Result<_, _>>()?
                    }
                };
                if values.is_empty()
                    || !values.len().is_multiple_of(channels)
                    || !values.iter().all(|v| v.is_finite())
                {
                    return Err("Invalid WAV sample data".into());
                }
                Ok(Self {
                    rate: spec.sample_rate,
                    frames: values
                        .chunks_exact(channels)
                        .map(|v| [v[0], v[channels - 1]])
                        .collect(),
                })
            }
        }
    }
}
#[derive(Clone)]
pub struct Bank {
    pub project: Project,
    pub samples: Vec<Arc<Sample>>,
}
impl Bank {
    /// Build a named bank and remap its referenced assets to bank-local indices.
    pub fn compile_group(project: &Project, name: &str) -> Result<Self> {
        project.validate()?;
        let mut p = project.clone();
        let mut pending: Vec<_> = project
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| e.bank == name && e.owner.is_none())
            .map(|(i, _)| i)
            .collect();
        let mut included = std::collections::BTreeSet::new();
        while let Some(i) = pending.pop() {
            if included.insert(i) {
                pending.extend(project.events[i].children.iter().map(|r| r.event));
            }
        }
        let indices: std::collections::BTreeMap<_, _> = included
            .iter()
            .enumerate()
            .map(|(i, &old)| (old, i))
            .collect();
        p.events = included
            .into_iter()
            .map(|old| {
                let mut e = project.events[old].clone();
                e.owner = e.owner.map(|i| indices[&i]);
                for r in &mut e.children {
                    r.event = indices[&r.event]
                }
                e
            })
            .collect();
        if p.events.is_empty() {
            return Err(format!("Unknown bank: {name}").into());
        }
        let mut map = std::collections::BTreeMap::new();
        p.assets.clear();
        let mut include_asset = |id: &mut usize| {
            *id = *map.entry(*id).or_insert_with(|| {
                let k = p.assets.len();
                p.assets.push(project.assets[*id].clone());
                k
            })
        };
        let mut has_dialogue = false;
        for clip in p
            .events
            .iter_mut()
            .flat_map(|e| &mut e.tracks)
            .flat_map(|t| &mut t.clips)
        {
            has_dialogue |= !clip.dialogue_key.is_empty();
            for id in &mut clip.choices {
                include_asset(id)
            }
        }
        if has_dialogue {
            for entry in &mut p.translations {
                include_asset(&mut entry.asset)
            }
        } else {
            p.translations.clear()
        }
        Self::compile(&p)
    }
    pub fn compile(project: &Project) -> Result<Self> {
        project.validate()?;
        let samples = project
            .assets
            .iter()
            .map(|a| Sample::from_asset(a).map(Arc::new))
            .collect::<Result<_>>()?;
        Ok(Self {
            project: project.clone(),
            samples,
        })
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        self.project.validate()?;
        let mut manifest = self.project.clone();
        for a in &mut manifest.assets {
            if let Asset::Wave(path) = a {
                *path = PathBuf::from(path.file_name().ok_or("Invalid asset path")?)
            }
        }
        let bytes = ron::to_string(&manifest)?.into_bytes();
        atomic_write(path, |file| {
            if manifest.stream_bank {
                let mut w = BufWriter::new(file);
                w.write_all(b"MAEBANK3")?;
                w.write_all(&u32::try_from(bytes.len())?.to_le_bytes())?;
                w.write_all(&bytes)?;
                let padding = (12 + bytes.len()).next_multiple_of(8) - (12 + bytes.len());
                w.write_all(&[0; 8][..padding])?;
                for sample in &self.samples {
                    w.write_all(&sample.rate.to_le_bytes())?;
                    w.write_all(&u32::try_from(sample.frames.len())?.to_le_bytes())?;
                    for frame in sample.frames.iter() {
                        for v in frame {
                            w.write_all(&v.to_le_bytes())?
                        }
                    }
                }
                w.flush()?;
                return Ok(());
            }
            file.write_all(PACKED)?;
            let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
            let mut w = BufWriter::new(encoder);
            w.write_all(&u32::try_from(bytes.len())?.to_le_bytes())?;
            w.write_all(&bytes)?;
            for s in &self.samples {
                w.write_all(&s.rate.to_le_bytes())?;
                w.write_all(&u32::try_from(s.frames.len())?.to_le_bytes())?;
                for f in s.frames.iter() {
                    for v in f {
                        w.write_all(&v.to_le_bytes())?
                    }
                }
            }
            w.into_inner().map_err(|e| e.into_error())?.finish()?;
            Ok(())
        })
    }
    pub fn load(path: &Path) -> Result<Self> {
        let mut r = BufReader::new(File::open(path)?);
        let mut magic = [0; 8];
        r.read_exact(&mut magic)?;
        match &magic {
            b"MAEBANK3" | b"M3SBANK3" => Self::load_stream(path),
            h if h == HEADER || h == b"M3SBANK1" => Self::read_body(r),
            h if h == PACKED || h == b"M3SBANK2" => {
                let mut decoder = flate2::bufread::GzDecoder::new(r);
                let bank = Self::read_body(BufReader::new(&mut decoder))?;
                let mut source = decoder.into_inner();
                if source.read(&mut [0])? > 0 {
                    return Err("Unexpected data after compressed bank".into());
                }
                Ok(bank)
            }
            _ => Err("Unsupported MAE bank".into()),
        }
    }
    fn load_stream(path: &Path) -> Result<Self> {
        if cfg!(target_endian = "big") {
            return Err("Streaming bank requires little endian output".into());
        }
        let map = crate::storage::Backing::open(path)?;
        let bytes = map.bytes();
        fn word(bytes: &[u8], i: usize) -> Result<u32> {
            Ok(u32::from_le_bytes(
                bytes
                    .get(i..i + 4)
                    .ok_or("Truncated streaming bank header")?
                    .try_into()?,
            ))
        }
        if !matches!(bytes.get(..8), Some(b"MAEBANK3" | b"M3SBANK3")) {
            return Err("Invalid streaming bank header".into());
        }
        let n = word(bytes, 8)? as usize;
        if n > 16 * 1024 * 1024 {
            return Err("Manifest too large".into());
        }
        let project: Project =
            ron::de::from_bytes(bytes.get(12..12 + n).ok_or("Truncated manifest")?)?;
        project.validate()?;
        let mut offset = (12 + n).next_multiple_of(8);
        let mut samples = Vec::new();
        for _ in &project.assets {
            let rate = word(bytes, offset)?;
            let count = word(bytes, offset + 4)? as usize;
            if !(1..=384000).contains(&rate) || count == 0 {
                return Err("Invalid streaming sample header".into());
            }
            offset += 8;
            let end = offset
                .checked_add(count.checked_mul(8).ok_or("Bad streaming length")?)
                .ok_or("Bad streaming offset")?;
            let frames = Frames::mapped(map.clone(), offset..end)?;
            samples.push(Arc::new(Sample { rate, frames }));
            offset = end;
        }
        if offset != bytes.len() {
            return Err("Unexpected streaming bank size".into());
        }
        Ok(Self { project, samples })
    }
    pub fn load_async(path: PathBuf) -> std::thread::JoinHandle<Result<Self>> {
        std::thread::spawn(move || Self::load(&path))
    }
    fn read_body(mut r: impl Read) -> Result<Self> {
        fn word(r: &mut impl Read) -> Result<u32> {
            let mut b = [0; 4];
            r.read_exact(&mut b)?;
            Ok(u32::from_le_bytes(b))
        }
        let size = word(&mut r)? as usize;
        if size > 16 * 1024 * 1024 {
            return Err("Manifest too large".into());
        }
        let mut bytes = vec![0; size];
        r.read_exact(&mut bytes)?;
        let project: Project = ron::de::from_bytes(&bytes)?;
        project.validate()?;
        let mut samples = Vec::new();
        for _ in &project.assets {
            let rate = word(&mut r)?;
            let count = word(&mut r)?;
            if rate == 0 || rate > 384000 || count == 0 {
                return Err("Invalid bank sample header".into());
            }
            let mut frames = Vec::new();
            for _ in 0..count {
                let f = [f32::from_bits(word(&mut r)?), f32::from_bits(word(&mut r)?)];
                if !f.iter().all(|v| v.is_finite()) {
                    return Err("Invalid PCM".into());
                }
                frames.push(f)
            }
            samples.push(Arc::new(Sample {
                rate,
                frames: frames.into(),
            }))
        }
        if r.read(&mut [0])? > 0 {
            return Err("Unexpected trailing bank data".into());
        }
        Ok(Self { project, samples })
    }
    pub fn event(&self, name: &str) -> Result<usize> {
        let path = name.strip_prefix("event:/").unwrap_or(name);
        self.project
            .events
            .iter()
            .position(|e| e.owner.is_none() && e.name == path)
            .ok_or_else(|| format!("Unknown event: {name}").into())
    }
}
