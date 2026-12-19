use super::*;
use std::ops::{Deref, Range};
use std::sync::Arc;
pub struct Frames(Storage);
enum Storage {
    Owned(Vec<[f32; 2]>),
    Mapped {
        data: Arc<Backing>,
        range: Range<usize>,
    },
}
pub(crate) struct Backing {
    #[cfg(windows)]
    bytes: memmap2::Mmap,
    #[cfg(windows)]
    _file: std::fs::File,
    #[cfg(not(windows))]
    bytes: Vec<u8>,
}
impl Backing {
    pub(crate) fn open(path: &Path) -> Result<Arc<Self>> {
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let file = std::fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(path)?;
            // The open handle denies write and delete sharing and remains alive with every sample view.
            let bytes = unsafe { memmap2::Mmap::map(&file)? };
            Ok(Arc::new(Self { bytes, _file: file }))
        }
        #[cfg(not(windows))]
        {
            Ok(Arc::new(Self {
                bytes: std::fs::read(path)?,
            }))
        }
    }
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}
impl Frames {
    pub(crate) fn mapped(data: Arc<Backing>, range: Range<usize>) -> Result<Self> {
        let bytes = data
            .bytes()
            .get(range.clone())
            .ok_or("Truncated streaming bank")?;
        bytemuck::try_cast_slice::<u8, [f32; 2]>(bytes).map_err(|_| "Unaligned streaming bank")?;
        Ok(Self(Storage::Mapped { data, range }))
    }
    pub fn is_file_backed(&self) -> bool {
        cfg!(windows) && matches!(self.0, Storage::Mapped { .. })
    }
}
impl From<Vec<[f32; 2]>> for Frames {
    fn from(v: Vec<[f32; 2]>) -> Self {
        Self(Storage::Owned(v))
    }
}
impl FromIterator<[f32; 2]> for Frames {
    fn from_iter<T: IntoIterator<Item = [f32; 2]>>(iter: T) -> Self {
        Self(Storage::Owned(iter.into_iter().collect()))
    }
}
impl Deref for Frames {
    type Target = [[f32; 2]];
    fn deref(&self) -> &Self::Target {
        match &self.0 {
            Storage::Owned(v) => v,
            Storage::Mapped { data, range } => bytemuck::cast_slice(&data.bytes()[range.clone()]),
        }
    }
}
