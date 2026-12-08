use crate::motion::Rect;
use anyhow::{Context, Result, ensure};
use std::{
    collections::HashMap,
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
use tiff::{
    ColorType,
    decoder::{ChunkType, Decoder, DecodingResult, Limits},
    tags::Tag,
};

#[derive(Clone, Copy)]
struct Level {
    size: [u32; 2],
    tile: [u32; 2],
}

pub(crate) struct Photo {
    pub path: PathBuf,
    pub size: [f64; 2],
    levels: Vec<Level>,
}

fn decoder(path: &Path) -> Result<Decoder<BufReader<File>>> {
    let file = File::open(path).with_context(|| format!("Cannot open {}", path.display()))?;
    let mut limits = Limits::default();
    limits.decoding_buffer_size = 16 * 1024 * 1024;
    Ok(Decoder::new(BufReader::new(file))?.with_limits(limits))
}

impl Photo {
    pub fn open(path: PathBuf) -> Result<Self> {
        let mut input = decoder(&path)?;
        let mut levels = Vec::<Level>::new();
        loop {
            let (w, h) = input.dimensions()?;
            let (tw, th) = input.chunk_dimensions();
            ensure!(
                input.get_chunk_type() == ChunkType::Tile,
                "{} must be a tiled TIFF",
                path.display()
            );
            ensure!(
                input.colortype()? == ColorType::RGB(8)
                    && input
                        .find_tag_unsigned::<u16>(Tag::PlanarConfiguration)?
                        .unwrap_or(1)
                        == 1
                    && input
                        .find_tag_unsigned::<u16>(Tag::Orientation)?
                        .unwrap_or(1)
                        == 1,
                "{} must contain top-left, interleaved 8-bit RGB",
                path.display()
            );
            ensure!(
                (1..=100_000).contains(&w)
                    && (1..=100_000).contains(&h)
                    && (16..=1024).contains(&tw)
                    && (16..=1024).contains(&th),
                "Unsupported TIFF dimensions"
            );
            ensure!(
                input.tile_count()? == w.div_ceil(tw) * h.div_ceil(th),
                "Unexpected TIFF tile count"
            );
            if let Some(previous) = levels.last() {
                ensure!(
                    w < previous.size[0] && h < previous.size[1],
                    "TIFF pages must be smaller overview levels"
                );
            }
            levels.push(Level {
                size: [w, h],
                tile: [tw, th],
            });
            if !input.more_images() {
                break;
            }
            ensure!(levels.len() < 12, "Too many TIFF overview levels");
            input.next_image()?;
        }
        Ok(Self {
            path,
            size: levels[0].size.map(f64::from),
            levels,
        })
    }

    pub fn layout(
        &self,
        visible: Rect,
        screen: [f64; 2],
        previous: Option<usize>,
    ) -> Result<Layout> {
        let mut choice = 0;
        for (index, level) in self.levels.iter().enumerate().skip(1) {
            let pixels: [f64; 2] =
                std::array::from_fn(|i| visible.size[i] * f64::from(level.size[i]) / self.size[i]);
            let threshold = if previous.is_some_and(|p| index <= p) {
                0.69
            } else {
                0.80
            };
            if (0..2).any(|i| pixels[i] < screen[i] * threshold) {
                break;
            }
            choice = index;
        }
        // Bound the working set even for very large displays.
        loop {
            let layout = Layout::new(self, choice, visible);
            if layout.size.into_iter().all(|n| n <= 4096)
                && u64::from(layout.size[0]) * u64::from(layout.size[1]) <= 9_000_000
            {
                return Ok(layout);
            }
            choice += 1;
            ensure!(
                choice < self.levels.len(),
                "A smaller tiled overview is needed for this display"
            );
        }
    }

    pub fn overview(&self) -> Option<Layout> {
        if self.levels.len() < 2 {
            return None;
        }
        let index = self.levels.len() - 1;
        let [width, height] = self.levels[index].size;
        (width <= 3072 && height <= 3072 && width * height <= 4_500_000).then(|| {
            Layout::new(
                self,
                index,
                Rect {
                    origin: [0.0; 2],
                    size: self.size,
                },
            )
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Layout {
    pub level: usize,
    pub bounds: Rect,
    pub size: [u32; 2],
    origin: [u32; 2],
    tile_range: [[u32; 2]; 2],
    level_size: [u32; 2],
    tile_size: [u32; 2],
}

impl Layout {
    fn new(photo: &Photo, index: usize, visible: Rect) -> Self {
        let level = photo.levels[index];
        let ratio: [f64; 2] = std::array::from_fn(|i| f64::from(level.size[i]) / photo.size[i]);
        let tile_range: [[u32; 2]; 2] = std::array::from_fn(|i| {
            let step = f64::from(level.tile[i]);
            let low = ((visible.origin[i] * ratio[i] - 128.0) / step)
                .floor()
                .max(0.0) as u32;
            let high = ((visible.end(i) * ratio[i] + 128.0) / step).ceil() as u32;
            [low, high.min(level.size[i].div_ceil(level.tile[i]))]
        });
        let origin = std::array::from_fn(|i| tile_range[i][0] * level.tile[i]);
        let size = std::array::from_fn(|i| {
            (tile_range[i][1] * level.tile[i]).min(level.size[i]) - origin[i]
        });
        let bounds = Rect {
            origin: std::array::from_fn(|i| f64::from(origin[i]) / ratio[i]),
            size: std::array::from_fn(|i| f64::from(size[i]) / ratio[i]),
        };
        Self {
            level: index,
            bounds,
            size,
            origin,
            tile_range,
            level_size: level.size,
            tile_size: level.tile,
        }
    }
}

pub(crate) struct Atlas {
    pub layout: Layout,
    pub rgba: Vec<u8>,
}

#[derive(Clone, Copy)]
pub(crate) struct Request {
    pub track: u64,
    pub photo: usize,
    pub layout: Layout,
    pub overview: bool,
}

pub(crate) struct Loader {
    request: Option<mpsc::SyncSender<Request>>,
    pub reply: mpsc::Receiver<(Request, Result<Atlas>)>,
    worker: Option<thread::JoinHandle<()>>,
}

impl Loader {
    pub fn start(paths: Vec<PathBuf>) -> Result<Self> {
        let (request, input) = mpsc::sync_channel::<Request>(1);
        // The player submits only one request at a time. The worker can deliver
        // its last reply even if the player has already stopped reading.
        let (output, reply) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("roman-photo-tiles".into())
            .spawn(move || {
                let mut active = None;
                let mut cache = HashMap::new();
                for request in input {
                    let key = (request.photo, request.layout.level);
                    let result = (|| {
                        if active.as_ref().map(|(old, _)| *old) != Some(key) {
                            cache.clear();
                            let mut reader = decoder(&paths[request.photo])?;
                            reader.seek_to_image(request.layout.level)?;
                            active = Some((key, reader));
                        }
                        let (_, reader) = active.as_mut().context("TIFF reader unavailable")?;
                        assemble(reader, request.layout, &mut cache)
                    })();
                    if output.send((request, result)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            request: Some(request),
            reply,
            worker: Some(worker),
        })
    }

    pub fn send(&self, request: Request) -> Result<()> {
        self.request
            .as_ref()
            .context("The photo loader stopped")?
            .try_send(request)?;
        Ok(())
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        drop(self.request.take());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn assemble(
    reader: &mut Decoder<BufReader<File>>,
    layout: Layout,
    cache: &mut HashMap<(u32, u32), Vec<u8>>,
) -> Result<Atlas> {
    let [[left, right], [top, bottom]] = layout.tile_range;
    cache.retain(|&(x, y), _| (left..right).contains(&x) && (top..bottom).contains(&y));
    let [tw, th] = layout.tile_size;
    let stride = layout.size[0] as usize * 4;
    let mut rgba = vec![0; stride * layout.size[1] as usize];

    for y in top..bottom {
        for x in left..right {
            let index = y * layout.level_size[0].div_ceil(tw) + x;
            let (w, h) = reader.chunk_data_dimensions(index);
            let rgb = match cache.entry((x, y)) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let DecodingResult::U8(rgb) = reader.read_chunk(index)? else {
                        anyhow::bail!("Expected an 8-bit RGB tile");
                    };
                    ensure!(rgb.len() == (w * h * 3) as usize, "Invalid tile length");
                    entry.insert(rgb)
                }
            };
            let x_out = (x * tw - layout.origin[0]) as usize;
            let y_out = (y * th - layout.origin[1]) as usize;
            for row in 0..h as usize {
                let source_offset = row * w as usize * 3;
                let target_offset = (y_out + row) * stride + x_out * 4;
                let (source, _) = rgb[source_offset..source_offset + w as usize * 3].as_chunks();
                let (target, _) =
                    rgba[target_offset..target_offset + w as usize * 4].as_chunks_mut();
                for (&[r, g, b], pixel) in source.iter().zip(target) {
                    *pixel = [r, g, b, 255];
                }
            }
        }
    }
    Ok(Atlas { layout, rgba })
}
