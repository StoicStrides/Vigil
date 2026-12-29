//! Puts it all on the screen with Direct3D 11. Every picture has already been painted, so the graphics card only has to
//! place them, and most of the screen is never touched at all.

use crate::geom::{Place, Rgb};
use crate::paper::*;
use crate::pics::{self, Dots, Image};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, Sender};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D::Fxc::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Threading::WaitForSingleObject;
use windows_numerics::{Matrix3x2, Vector2};

const CORNERS: usize = 32 * 1024;
const FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Corner {
    at: [f32; 2],
    on: [f32; 2],
    here: [f32; 2],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Numbers {
    rows: [[f32; 4]; 3],
    ink: [f32; 4],
    shape: [f32; 4],
    screen: [f32; 4],
    lamp: [f32; 4],
    rings: [[f32; 4]; 6],
}

struct Texture {
    view: ID3D11ShaderResourceView,
    wide: f32,
    high: f32,
    dots: Dots,
}
/// Direct3D's device may be used from any thread, though its context may not.
struct Carried<T>(T);
unsafe impl<T> Send for Carried<T> {}

struct Written {
    layout: IDWriteTextLayout,
    card: Card,
    /// How far each line starts and ends from the top, in dots.
    lines: Vec<(f32, f32)>,
    texture: Option<Texture>,
    used: u64,
    /// Only the outlines, this thick: what it says, in which font, and how big.
    line: Option<(Vec<u32>, Font, f32, f32)>,
}

type Said = (String, Font, u32, u32, u32);

/// Somewhere to draw that isn't the screen.
struct Sheet {
    target: ID3D11RenderTargetView,
    view: ID3D11ShaderResourceView,
}

pub struct Gpu {
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    chain: Option<IDXGISwapChain2>,
    ready: HANDLE,
    target: Option<ID3D11RenderTargetView>,
    picture: Option<ID3D11Texture2D>,
    /// The scene as it was when the controls began to slide over it.
    kept: Option<(ID3D11Texture2D, (u32, u32))>,
    size: (u32, u32),
    sheets: Vec<Sheet>,
    /// How many of those are being drawn on, one on top of another.
    deep: usize,
    /// How many dots there are to a unit, and how bright everything is.
    k: f32,
    pub gain: f32,

    corner: ID3D11VertexShader,
    shades: [ID3D11PixelShader; 12],
    layout: ID3D11InputLayout,
    corners: ID3D11Buffer,
    used: usize,
    numbers: ID3D11Buffer,
    grids: HashMap<(usize, usize), ID3D11Buffer>,
    smooth: [ID3D11SamplerState; 2],
    over: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    bound: bool,

    loaded: HashMap<Pic, Texture>,
    coming: HashSet<Pic>,
    wanted: HashSet<Pic>,
    ask: Sender<Pic>,
    done: Receiver<Carried<(Pic, Option<Texture>)>>,
    /// Waits for each picture, for when only the finished result matters.
    pub patient: bool,

    pen: ID2D1DeviceContext,
    draw: ID2D1Factory1,
    write: IDWriteFactory5,
    /// Each weight of the typeface: a shelf with only that on it, and what Windows calls it.
    fonts: Vec<(IDWriteFontCollection1, HSTRING, DWRITE_FONT_WEIGHT)>,
    formats: HashMap<(Font, u32), IDWriteTextFormat>,
    written: HashMap<Said, u32>,
    cards: HashMap<u32, Written>,
    next: u32,
    frame: u64,
    /// The name of the graphics card, for the self-check.
    pub name: String,
}

const PIC: usize = 0;
const WORDS: usize = 1;
const PLAIN: usize = 2;
const MOON: usize = 3;
const SHINE: usize = 4;
const GLOW: usize = 5;
const THREAD: usize = 6;
const BEND: usize = 7;
const RIPPLE: usize = 8;
const SWELL: usize = 9;
const DUST: usize = 10;
const HOLE: usize = 11;

fn shader(entry: &str, model: PCSTR) -> Result<ID3DBlob> {
    let code = include_str!("shaders.hlsl");
    let entry = std::ffi::CString::new(entry).unwrap();
    let (mut out, mut wrong) = (None, None);
    let r = unsafe {
        D3DCompile(
            code.as_ptr() as _,
            code.len(),
            None,
            None,
            None,
            PCSTR(entry.as_ptr() as _),
            model,
            D3DCOMPILE_OPTIMIZATION_LEVEL3,
            0,
            &mut out,
            Some(&mut wrong),
        )
    };
    if let Err(e) = r {
        let why = wrong.map(|w: ID3DBlob| String::from_utf8_lossy(bytes(&w)).to_string()).unwrap_or_default();
        return Err(Error::new(e.code(), why));
    }
    out.ok_or_else(Error::empty)
}
fn bytes(b: &ID3DBlob) -> &[u8] {
    unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()) }
}

fn upload(device: &ID3D11Device, i: &Image) -> Result<Texture> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: i.wide,
        Height: i.high,
        MipLevels: i.sizes.len() as u32,
        ArraySize: 1,
        Format: match i.dots {
            Dots::Four => DXGI_FORMAT_R8G8B8A8_UNORM,
            Dots::Two => DXGI_FORMAT_R8G8_UNORM,
            Dots::One => DXGI_FORMAT_R8_UNORM,
            Dots::Half => DXGI_FORMAT_R16G16B16A16_FLOAT,
        },
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_IMMUTABLE,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        ..Default::default()
    };
    let data: Vec<D3D11_SUBRESOURCE_DATA> = i
        .sizes
        .iter()
        .enumerate()
        .map(|(n, s)| D3D11_SUBRESOURCE_DATA {
            pSysMem: s.as_ptr() as _,
            SysMemPitch: (i.wide >> n).max(1) * i.dots.size() as u32,
            SysMemSlicePitch: 0,
        })
        .collect();
    let (mut t, mut view) = (None, None);
    unsafe {
        device.CreateTexture2D(&desc, Some(data.as_ptr()), Some(&mut t))?;
        device.CreateShaderResourceView(t.as_ref().unwrap(), None, Some(&mut view))?;
    }
    Ok(Texture { view: view.unwrap(), wide: i.wide as f32, high: i.high as f32, dots: i.dots })
}

impl Gpu {
    /// [tell] is called from another thread whenever a picture is ready.
    pub fn new(tell: impl Fn() + Send + 'static) -> Result<Gpu> {
        let (device, context) = Self::device(D3D_DRIVER_TYPE_HARDWARE).or_else(|_| Self::device(D3D_DRIVER_TYPE_WARP))?;
        let dxgi: IDXGIDevice1 = device.cast()?;
        let name = unsafe { dxgi.GetAdapter()?.GetDesc()? }.Description;
        let name = String::from_utf16_lossy(name.split(|c| *c == 0).next().unwrap_or_default());
        let code = shader("corner", s!("vs_4_0"))?;
        let (mut corner, mut layout) = (None, None);
        let item = |name: PCSTR, index: u32, offset: u32| D3D11_INPUT_ELEMENT_DESC {
            SemanticName: name,
            SemanticIndex: index,
            Format: DXGI_FORMAT_R32G32_FLOAT,
            InputSlot: 0,
            AlignedByteOffset: offset,
            InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA,
            InstanceDataStepRate: 0,
        };
        let items = [item(s!("POSITION"), 0, 0), item(s!("TEXCOORD"), 0, 8), item(s!("TEXCOORD"), 1, 16)];
        unsafe {
            device.CreateVertexShader(bytes(&code), None, Some(&mut corner))?;
            device.CreateInputLayout(&items, bytes(&code), Some(&mut layout))?;
        }
        let mut shades = vec![];
        for entry in ["pic", "words", "plain", "moon", "shine", "glow", "thread", "bend", "ripple", "swell", "dust", "hole"] {
            let mut p = None;
            unsafe { device.CreatePixelShader(bytes(&shader(entry, s!("ps_4_0"))?), None, Some(&mut p))? };
            shades.push(p.unwrap());
        }
        let buffer = |size: usize, bind: D3D11_BIND_FLAG| -> Result<ID3D11Buffer> {
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: size as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: bind.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut b = None;
            unsafe { device.CreateBuffer(&desc, None, Some(&mut b))? };
            Ok(b.unwrap())
        };
        let sampler = |around: D3D11_TEXTURE_ADDRESS_MODE| -> Result<ID3D11SamplerState> {
            let desc = D3D11_SAMPLER_DESC {
                // The smaller copies keep fine hairs from sparkling, even on a wing that's nearly edge on.
                Filter: D3D11_FILTER_ANISOTROPIC,
                AddressU: around,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                // Leans towards the sharper of the two sizes that it's between.
                MipLODBias: -0.25,
                MaxLOD: f32::MAX,
                MaxAnisotropy: 4,
                ComparisonFunc: D3D11_COMPARISON_NEVER,
                ..Default::default()
            };
            let mut s = None;
            unsafe { device.CreateSamplerState(&desc, Some(&mut s))? };
            Ok(s.unwrap())
        };
        let mut blend = D3D11_BLEND_DESC::default();
        blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
            BlendEnable: true.into(),
            SrcBlend: D3D11_BLEND_ONE,
            DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOp: D3D11_BLEND_OP_ADD,
            SrcBlendAlpha: D3D11_BLEND_ONE,
            DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
            BlendOpAlpha: D3D11_BLEND_OP_ADD,
            RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
        };
        let raster = D3D11_RASTERIZER_DESC {
            FillMode: D3D11_FILL_SOLID,
            CullMode: D3D11_CULL_NONE,
            DepthClipEnable: true.into(),
            ScissorEnable: true.into(),
            ..Default::default()
        };
        let (mut over, mut raster_state) = (None, None);
        unsafe {
            device.CreateBlendState(&blend, Some(&mut over))?;
            device.CreateRasterizerState(&raster, Some(&mut raster_state))?;
        }

        // Words
        let (pen, draw) = unsafe {
            let d2: ID2D1Factory1 = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            (d2.CreateDevice(&dxgi)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?, d2)
        };
        let (write, fonts) = unsafe {
            let write: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_ISOLATED)?;
            let shelf = write.CreateInMemoryFontFileLoader()?;
            write.RegisterFontFileLoader(&shelf)?;
            let mut fonts = vec![];
            // All four files say that they're the same font, so they're kept apart, and Windows is asked what to call each.
            for f in [pics::SAIRA_200, pics::SAIRA_300, pics::SAIRA_400, pics::SAIRA_500, pics::CORMORANT] {
                let file = shelf.CreateInMemoryFontFileReference(&write, f.as_ptr() as _, f.len() as u32, None)?;
                let set = write.CreateFontSetBuilder()?;
                set.AddFontFile(&file)?;
                let one = write.CreateFontCollectionFromFontSet(&set.CreateFontSet()?)?;
                let family = one.cast::<IDWriteFontCollection>()?.GetFontFamily(0)?;
                let names = family.GetFamilyNames()?;
                let mut name = vec![0u16; names.GetStringLength(0)? as usize + 1];
                names.GetString(0, &mut name)?;
                name.pop();
                let weight = family.GetFont(0)?.GetWeight();
                fonts.push((one, HSTRING::from_wide(&name), weight));
            }
            (write, fonts)
        };

        // Unpacking happens on a thread of its own, one picture at a time and out of the way of everything else.
        let (ask, asked) = channel::<Pic>();
        let (finished, done) = channel();
        let to = Carried(device.clone());
        std::thread::Builder::new()
            .name("pictures".into())
            .spawn(move || {
                let to = to;
                unsafe {
                    use windows::Win32::System::Threading::*;
                    let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
                }
                for p in asked {
                    let t = pics::load(p).ok().and_then(|i| upload(&to.0, &i).ok());
                    if finished.send(Carried((p, t))).is_err() {
                        return;
                    }
                    tell();
                }
            })
            .map_err(|_| Error::from(E_OUTOFMEMORY))?;

        Ok(Gpu {
            corners: buffer(CORNERS * size_of::<Corner>(), D3D11_BIND_VERTEX_BUFFER)?,
            numbers: buffer(size_of::<Numbers>(), D3D11_BIND_CONSTANT_BUFFER)?,
            smooth: [sampler(D3D11_TEXTURE_ADDRESS_CLAMP)?, sampler(D3D11_TEXTURE_ADDRESS_WRAP)?],
            corner: corner.unwrap(),
            layout: layout.unwrap(),
            shades: shades.try_into().ok().unwrap(),
            over: over.unwrap(),
            raster: raster_state.unwrap(),
            device,
            context,
            chain: None,
            ready: HANDLE::default(),
            target: None,
            picture: None,
            kept: None,
            size: (0, 0),
            sheets: vec![],
            deep: 0,
            k: 1.,
            gain: 1.,
            used: CORNERS,
            grids: HashMap::new(),
            bound: false,
            loaded: HashMap::new(),
            coming: HashSet::new(),
            wanted: HashSet::new(),
            ask,
            done,
            patient: false,
            pen,
            draw,
            write,
            fonts,
            formats: HashMap::new(),
            written: HashMap::new(),
            cards: HashMap::new(),
            next: 1,
            frame: 0,
            name,
        })
    }

    fn device(kind: D3D_DRIVER_TYPE) -> Result<(ID3D11Device, ID3D11DeviceContext)> {
        let (mut d, mut c) = (None, None);
        let levels = [D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0];
        // The second try is for anything too old to know the newest of those.
        for levels in [&levels[..], &levels[1..]] {
            let r = unsafe {
                D3D11CreateDevice(
                    None,
                    kind,
                    HMODULE::default(),
                    D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                    Some(levels),
                    D3D11_SDK_VERSION,
                    Some(&mut d),
                    None,
                    Some(&mut c),
                )
            };
            if r.is_ok() {
                break;
            }
        }
        Ok((d.ok_or_else(|| Error::from(DXGI_ERROR_UNSUPPORTED))?, c.unwrap()))
    }

    /// Gets a window ready to be drawn in.
    pub fn attach(&mut self, window: HWND, w: u32, h: u32) -> Result<()> {
        let desc = DXGI_SWAP_CHAIN_DESC1 {
            Width: w,
            Height: h,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            // One more than it needs, and two under way at once, so that a picture that takes a little too long is a
            // little late instead of missing its turn altogether.
            BufferCount: 3,
            Scaling: DXGI_SCALING_NONE,
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            AlphaMode: DXGI_ALPHA_MODE_IGNORE,
            Flags: DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT.0 as u32,
            ..Default::default()
        };
        unsafe {
            let factory: IDXGIFactory2 = self.device.cast::<IDXGIDevice1>()?.GetAdapter()?.GetParent()?;
            let chain: IDXGISwapChain2 = factory.CreateSwapChainForHwnd(&self.device, window, &desc, None, None)?.cast()?;
            factory.MakeWindowAssociation(window, DXGI_MWA_NO_ALT_ENTER)?;
            chain.SetMaximumFrameLatency(2)?;
            self.ready = chain.GetFrameLatencyWaitableObject();
            self.chain = Some(chain);
        }
        self.size = (w, h);
        Ok(())
    }

    pub fn resize(&mut self, w: u32, h: u32) -> Result<()> {
        if self.size == (w, h) || w == 0 || h == 0 {
            return Ok(());
        }
        self.target = None;
        self.sheets.clear();
        self.size = (w, h);
        self.bound = false;
        if let Some(c) = &self.chain {
            unsafe {
                self.context.ClearState();
                self.context.Flush();
                c.ResizeBuffers(0, w, h, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT)?;
            }
        }
        Ok(())
    }

    /// Somewhere to draw that nobody sees, for taking pictures of the screens.
    pub fn canvas(&mut self, w: u32, h: u32) -> Result<()> {
        self.size = (w, h);
        self.sheets.clear();
        self.picture = Some(self.blank(w, h)?);
        self.target = None;
        self.bound = false;
        Ok(())
    }
    fn blank(&self, w: u32, h: u32) -> Result<ID3D11Texture2D> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            ..Default::default()
        };
        let mut t = None;
        unsafe { self.device.CreateTexture2D(&desc, None, Some(&mut t))? };
        Ok(t.unwrap())
    }

    /// Waits until the screen can take another picture, so that each is drawn as late as possible.
    pub fn wait(&self) {
        if self.chain.is_some() && !self.ready.is_invalid() {
            unsafe { WaitForSingleObject(self.ready, 100) };
        }
    }

    pub fn begin(&mut self, k: f32) -> Result<()> {
        self.frame += 1;
        if self.k != k {
            self.k = k;
            self.written.clear();
            self.cards.clear();
        }
        self.collect(false);
        if self.target.is_none() {
            let mut t = None;
            unsafe {
                let back: ID3D11Texture2D = match (&self.chain, &self.picture) {
                    (Some(c), _) => c.GetBuffer(0)?,
                    (_, Some(p)) => p.clone(),
                    _ => return Err(Error::empty()),
                };
                self.device.CreateRenderTargetView(&back, None, Some(&mut t))?;
            }
            self.target = t;
        }
        self.bound = false;
        self.deep = 0;
        unsafe { self.context.ClearRenderTargetView(self.target.as_ref().unwrap(), &[0., 0., 0., 1.]) };
        self.tidy();
        Ok(())
    }

    /// Remembers everything that's been drawn so far.
    pub fn keep(&mut self) -> Result<()> {
        if self.kept.as_ref().is_none_or(|k| k.1 != self.size) {
            self.kept = Some((self.blank(self.size.0, self.size.1)?, self.size));
        }
        let from = unsafe { self.target.as_ref().ok_or_else(Error::empty)?.GetResource()? };
        unsafe { self.context.CopyResource(&self.kept.as_ref().unwrap().0, &from) };
        Ok(())
    }
    /// Puts back what was remembered, instead of drawing it all again. False if there's nothing of the right size.
    pub fn recall(&mut self) -> bool {
        let (Some((t, size)), Some(to)) = (&self.kept, &self.target) else { return false };
        let Ok(to) = (unsafe { to.GetResource() }) else { return false };
        if *size == self.size {
            unsafe { self.context.CopyResource(&to, t) };
        }
        *size == self.size
    }
    /// It's a whole screen's worth of memory, so it isn't held on to.
    pub fn forget(&mut self) {
        self.kept = None;
    }

    /// Shows what's been drawn, and keeps it there for this many of the screen's frames. False if nobody can see it.
    pub fn show(&mut self, hold: u32) -> Result<bool> {
        let Some(c) = &self.chain else { return Ok(true) };
        let r = unsafe { c.Present(hold, DXGI_PRESENT(0)) };
        self.bound = false;
        r.ok()?;
        Ok(r != DXGI_STATUS_OCCLUDED)
    }

    /// Lets the graphics driver give back whatever it's only keeping in case it's needed.
    pub fn rest(&self) {
        if let Ok(d) = self.device.cast::<IDXGIDevice3>() {
            unsafe { d.Trim() };
        }
    }

    /// What's on the canvas, as red, green and blue.
    pub fn copy(&self) -> Result<Vec<u8>> {
        let (w, h) = self.size;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: w,
            Height: h,
            MipLevels: 1,
            ArraySize: 1,
            Format: FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_STAGING,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..Default::default()
        };
        let mut t = None;
        let mut out = Vec::with_capacity((w * h * 3) as usize);
        unsafe {
            self.device.CreateTexture2D(&desc, None, Some(&mut t))?;
            let t: ID3D11Texture2D = t.unwrap();
            self.context.CopyResource(&t, self.picture.as_ref().unwrap());
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&t, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
            for y in 0..h as usize {
                let row = std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize), w as usize * 4);
                out.extend(row.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]));
            }
            self.context.Unmap(&t, 0);
        }
        Ok(out)
    }

    /// Which typeface the words are really in, for the self-check.
    pub fn typeface(&mut self) -> String {
        let named = |g: &mut Gpu| -> Result<String> {
            let w = g.lay_out("Vigil", Font::Regular, 16., None)?;
            unsafe {
                let mut name = [0u16; 100];
                let mut shelf = None;
                w.layout.GetFontFamilyName(0, &mut name, None)?;
                w.layout.GetFontCollection(0, &mut shelf, None)?;
                let (mut at, mut there) = (0, BOOL(0));
                shelf.ok_or_else(Error::empty)?.FindFamilyName(PCWSTR(name.as_ptr()), &mut at, &mut there)?;
                let name = String::from_utf16_lossy(name.split(|c| *c == 0).next().unwrap_or_default());
                Ok(format!("{name}, {}", if there.as_bool() { "found" } else { "missing" }))
            }
        };
        named(self).unwrap_or_else(|e| e.to_string())
    }

    /// How much room the pictures take on the graphics card, in megabytes.
    pub fn weight(&self) -> f32 {
        self.loaded.values().map(|t| t.wide * t.high * t.dots.size() as f32 * 1.33).sum::<f32>() / 1e6
    }

    fn collect(&mut self, wait: bool) {
        while let Some(Carried((p, t))) = if wait && !self.coming.is_empty() { self.done.recv().ok() } else { self.done.try_recv().ok() } {
            self.coming.remove(&p);
            if let (Some(t), true) = (t, self.wanted.contains(&p)) {
                self.loaded.insert(p, t);
            }
        }
    }

    // Drawing

    fn bind(&mut self) {
        if self.bound {
            return;
        }
        self.bound = true;
        let (w, h) = self.size;
        unsafe {
            let c = &self.context;
            let to = if self.deep > 0 { Some(self.sheets[self.deep - 1].target.clone()) } else { self.target.clone() };
            c.OMSetRenderTargets(Some(&[to]), None);
            c.OMSetBlendState(&self.over, None, u32::MAX);
            c.RSSetState(&self.raster);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0., TopLeftY: 0., Width: w as f32, Height: h as f32, MinDepth: 0., MaxDepth: 1. }]));
            c.RSSetScissorRects(Some(&[RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 }]));
            c.IASetInputLayout(&self.layout);
            c.IASetVertexBuffers(0, 1, Some(&Some(self.corners.clone())), Some(&(size_of::<Corner>() as u32)), Some(&0));
            c.VSSetShader(&self.corner, None);
            c.VSSetConstantBuffers(0, Some(&[Some(self.numbers.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.numbers.clone())]));
        }
    }

    /// Gives the graphics card some corners, and says where they went.
    fn put(&mut self, corners: &[Corner]) -> Option<u32> {
        if corners.len() > CORNERS {
            return None;
        }
        let how = if self.used + corners.len() > CORNERS {
            self.used = 0;
            D3D11_MAP_WRITE_DISCARD
        } else {
            D3D11_MAP_WRITE_NO_OVERWRITE
        };
        let at = self.used;
        unsafe {
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&self.corners, 0, how, 0, Some(&mut m)).ok()?;
            std::ptr::copy_nonoverlapping(corners.as_ptr(), (m.pData as *mut Corner).add(at), corners.len());
            self.context.Unmap(&self.corners, 0);
        }
        self.used += corners.len();
        Some(at as u32)
    }

    fn set(&mut self, shade: usize, texture: Option<&ID3D11ShaderResourceView>, wrap: bool, n: &Numbers) -> bool {
        self.bind();
        unsafe {
            let c = &self.context;
            let mut m = D3D11_MAPPED_SUBRESOURCE::default();
            if c.Map(&self.numbers, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut m)).is_err() {
                return false;
            }
            let mut n = *n;
            n.screen = [self.size.0 as f32, self.size.1 as f32, self.gain, n.screen[3]];
            std::ptr::copy_nonoverlapping(&n, m.pData as *mut Numbers, 1);
            c.Unmap(&self.numbers, 0);
            c.PSSetShader(&self.shades[shade], None);
            c.PSSetShaderResources(0, Some(&[texture.cloned()]));
            c.PSSetSamplers(0, Some(&[Some(self.smooth[wrap as usize].clone())]));
        }
        true
    }

    /// A rectangle, as [x, y, wide, high], showing [on] of a picture as [left, top, right, bottom].
    fn square(&mut self, at: &Place, to: [f32; 4], on: [f32; 4], shade: usize, texture: Option<&ID3D11ShaderResourceView>, n: &Numbers) {
        let c = |i: usize, j: usize| {
            let (x, y) = (to[0] + to[2] * i as f32, to[1] + to[3] * j as f32);
            let (px, py) = at.of(x, y);
            Corner { at: [px, py], on: [on[i * 2], on[1 + j * 2]], here: [x, y] }
        };
        let corners = [c(0, 0), c(1, 0), c(0, 1), c(1, 1)];
        self.strip(&corners, shade, texture, n);
    }
    fn strip(&mut self, corners: &[Corner; 4], shade: usize, texture: Option<&ID3D11ShaderResourceView>, n: &Numbers) {
        // Nothing that's off the screen is worth sending.
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let out = |f: &dyn Fn(&Corner) -> bool| corners.iter().all(f);
        if out(&|c| c.at[0] < 0.) || out(&|c| c.at[0] > w) || out(&|c| c.at[1] < 0.) || out(&|c| c.at[1] > h) {
            return;
        }
        let Some(first) = self.put(corners) else { return };
        if self.set(shade, texture, false, n) {
            unsafe {
                self.context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
                self.context.Draw(4, first);
            }
        }
    }

    fn grid(&mut self, across: usize, down: usize) -> Option<ID3D11Buffer> {
        if let Some(b) = self.grids.get(&(across, down)) {
            return Some(b.clone());
        }
        let mut order: Vec<u16> = vec![];
        for r in 0..down {
            for q in 0..across {
                let a = (r * (across + 1) + q) as u16;
                let b = a + across as u16 + 1;
                order.extend([a, a + 1, b, a + 1, b + 1, b]);
            }
        }
        let desc = D3D11_BUFFER_DESC {
            ByteWidth: (order.len() * 2) as u32,
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_INDEX_BUFFER.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: order.as_ptr() as _, ..Default::default() };
        let mut b = None;
        unsafe { self.device.CreateBuffer(&desc, Some(&data), Some(&mut b)).ok()? };
        self.grids.insert((across, down), b.clone()?);
        b
    }
    #[allow(clippy::too_many_arguments)]
    fn bent(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], from: Option<&[[f32; 2]]>, t: &Tint) {
        let Some((view, dots)) = self.loaded.get(&p).map(|t| (t.view.clone(), t.dots)) else { return };
        let corners: Vec<Corner> = points
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let (x, y) = at.of(q[0], q[1]);
                let on = from.map_or_else(|| [(i % (across + 1)) as f32 / across as f32, (i / (across + 1)) as f32 / down as f32], |f| f[i]);
                Corner { at: [x, y], on, here: *q }
            })
            .collect();
        let (Some(first), Some(order)) = (self.put(&corners), self.grid(across, down)) else { return };
        if self.set(PIC, Some(&view), from.is_some(), &tinted(t, dots)) {
            unsafe {
                self.context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
                self.context.IASetIndexBuffer(&order, DXGI_FORMAT_R16_UINT, 0);
                self.context.DrawIndexed((across * down * 6) as u32, 0, first as i32);
            }
        }
    }

    // Words

    fn format(&mut self, font: Font, px: f32) -> Result<IDWriteTextFormat> {
        if let Some(f) = self.formats.get(&(font, px.to_bits())) {
            return Ok(f.clone());
        }
        let (shelf, name, weight) = &self.fonts[font as usize];
        let f = unsafe { self.write.CreateTextFormat(name, shelf, *weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, px, w!("en-GB"))? };
        if self.formats.len() > 60 {
            self.formats.clear();
        }
        self.formats.insert((font, px.to_bits()), f.clone());
        Ok(f)
    }

    fn lay_out(&mut self, text: &str, font: Font, size: f32, wrap: Option<f32>) -> Result<Written> {
        let px = size * self.k;
        let format = self.format(font, px)?;
        let wide: Vec<u16> = text.encode_utf16().collect();
        unsafe {
            let layout = self.write.CreateTextLayout(&wide, &format, wrap.map_or(1e5, |w| w * self.k), 1e6)?;
            layout.SetWordWrapping(if wrap.is_some() { DWRITE_WORD_WRAPPING_EMERGENCY_BREAK } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            // The typeface leaves a lot of room between lines, more than a message needs.
            layout.SetLineSpacing(DWRITE_LINE_SPACING_METHOD_UNIFORM, px * 1.36, px * 1.05)?;
            if font == Font::Serif {
                // Numbers that all stand on the line and are as tall as each other.
                let how = self.write.CreateTypography()?;
                how.AddFontFeature(DWRITE_FONT_FEATURE { nameTag: DWRITE_FONT_FEATURE_TAG_LINING_FIGURES, parameter: 1 })?;
                layout.SetTypography(&how, DWRITE_TEXT_RANGE { startPosition: 0, length: wide.len() as u32 })?;
            }
            let mut m = DWRITE_TEXT_METRICS::default();
            layout.GetMetrics(&mut m)?;
            let high = px * 1.36;
            let lines = (0..m.lineCount).map(|i| (i as f32 * high, (i + 1) as f32 * high)).collect();
            let k = self.k;
            let card = Card {
                id: self.next,
                w: m.widthIncludingTrailingWhitespace.min(m.layoutWidth) / k,
                h: m.lineCount as f32 * high / k,
                base: px * 1.05 / k,
                lines: m.lineCount,
            };
            Ok(Written { layout, card, lines, texture: None, used: self.frame, line: None })
        }
    }

    /// Writes it out, the first time that it's really wanted.
    fn ink(&mut self, id: u32) -> Option<()> {
        let c = self.cards.get(&id)?;
        if c.texture.is_some() {
            return Some(());
        }
        let k = self.k;
        let (w, h) = ((c.card.w * k).ceil() as u32 + EDGE * 2, (c.card.h * k).ceil() as u32 + EDGE * 2);
        let t = self.blank(w.min(8192), h.min(16384)).ok()?;
        unsafe {
            let surface: IDXGISurface = t.cast().ok()?;
            let how = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT { format: FORMAT, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
                dpiX: 96.,
                dpiY: 96.,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                colorContext: std::mem::ManuallyDrop::new(None),
            };
            let page = self.pen.CreateBitmapFromDxgiSurface(&surface, Some(&how)).ok()?;
            self.pen.SetTarget(&page);
            self.pen.BeginDraw();
            self.pen.Clear(None);
            self.pen.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let white = self.pen.CreateSolidColorBrush(&D2D1_COLOR_F { r: 1., g: 1., b: 1., a: 1. }, None).ok()?;
            let at = corner_at(EDGE as f32);
            if let Some((text, font, px, line)) = &c.line {
                let shape = self.trace(text, *font, *px).ok()?;
                self.pen.SetTransform(&Matrix3x2::translation(EDGE as f32, EDGE as f32 + c.card.base * k));
                self.pen.DrawGeometry(&shape, &white, *line, None);
                self.pen.SetTransform(&Matrix3x2::identity());
            } else {
                self.pen.DrawTextLayout(at, &c.layout, &white, D2D1_DRAW_TEXT_OPTIONS_NO_SNAP | D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT);
            }
            let r = self.pen.EndDraw(None, None);
            self.pen.SetTarget(None);
            // Direct2D has been using the same graphics card, so nothing's where it was left.
            self.bound = false;
            r.ok()?;
            let mut view = None;
            self.device.CreateShaderResourceView(&t, None, Some(&mut view)).ok()?;
            self.cards.get_mut(&id)?.texture = Some(Texture { view: view?, wide: w as f32, high: h as f32, dots: Dots::Four });
        }
        Some(())
    }

    /// The outlines of some numbers, standing at nothing.
    fn trace(&self, text: &[u32], font: Font, px: f32) -> Result<ID2D1PathGeometry1> {
        unsafe {
            let face = self.face(font)?;
            let mut signs = vec![0u16; text.len()];
            face.GetGlyphIndices(text.as_ptr(), text.len() as u32, signs.as_mut_ptr())?;
            let steps = self.steps(&face, &signs, px)?;
            let shape = self.draw.CreatePathGeometry()?;
            let sink = shape.Open()?;
            face.GetGlyphRunOutline(px, signs.as_ptr(), Some(steps.as_ptr()), None, signs.len() as u32, false, false, &sink)?;
            sink.Close()?;
            Ok(shape)
        }
    }
    fn face(&self, font: Font) -> Result<IDWriteFontFace> {
        unsafe { self.fonts[font as usize].0.cast::<IDWriteFontCollection>()?.GetFontFamily(0)?.GetFont(0)?.CreateFontFace() }
    }
    /// How far it is from the start of each to the start of the next.
    fn steps(&self, face: &IDWriteFontFace, signs: &[u16], px: f32) -> Result<Vec<f32>> {
        unsafe {
            let mut all = DWRITE_FONT_METRICS::default();
            face.GetMetrics(&mut all);
            let mut each = vec![DWRITE_GLYPH_METRICS::default(); signs.len()];
            face.GetDesignGlyphMetrics(signs.as_ptr(), signs.len() as u32, each.as_mut_ptr(), false)?;
            Ok(each.iter().map(|g| g.advanceWidth as f32 * px / all.designUnitsPerEm as f32).collect())
        }
    }

    /// Throws away words that haven't been needed for a while, and big ones as soon as they aren't.
    fn tidy(&mut self) {
        let room = |c: &Written| c.texture.as_ref().map_or(0., |t| t.wide * t.high * 4.);
        let full = self.cards.values().map(room).sum::<f32>() > 6e7;
        if !full && (self.cards.len() < 80 || self.frame % 64 != 0) {
            return;
        }
        let old = self.frame.saturating_sub(if full { 2 } else { 240 });
        self.cards.retain(|_, c| c.used >= old);
        let cards = &self.cards;
        self.written.retain(|_, id| cards.contains_key(id));
    }
}

/// Room around words, so that nothing's cut off at the sides.
const EDGE: u32 = 12;

fn corner_at(v: f32) -> Vector2 {
    Vector2 { X: v, Y: v }
}

fn tinted(t: &Tint, dots: Dots) -> Numbers {
    let row = |r: [f32; 3]| [r[0], r[1], r[2], 0.];
    Numbers { rows: t.m.map(row), ink: [0., 0., 0., t.alpha], shape: [(dots == Dots::Two) as i32 as f32, 0., 0., 0.], ..Default::default() }
}
fn inked(c: Rgb, a: f32) -> [f32; 4] {
    [c.0, c.1, c.2, a]
}

impl Paper for Gpu {
    fn want(&mut self, all: &[Pic]) {
        self.wanted = all.iter().copied().collect();
        self.loaded.retain(|p, _| self.wanted.contains(p));
        for p in all {
            if !self.loaded.contains_key(p) && self.coming.insert(*p) {
                let _ = self.ask.send(*p);
            }
        }
        if self.patient {
            self.collect(true);
        }
    }
    fn has(&self, p: Pic) -> bool {
        self.loaded.contains_key(&p)
    }

    fn pic(&mut self, p: Pic, at: &Place, to: [f32; 4], t: &Tint) {
        if t.alpha < 0.002 {
            return;
        }
        if let Some((view, dots)) = self.loaded.get(&p).map(|t| (t.view.clone(), t.dots)) {
            self.square(at, to, [0., 0., 1., 1.], PIC, Some(&view), &tinted(t, dots));
        }
    }
    fn mesh(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], t: &Tint) {
        self.bent(p, at, across, down, points, None, t);
    }
    fn wrapped(&mut self, p: Pic, at: &Place, across: usize, down: usize, points: &[[f32; 2]], from: &[[f32; 2]], t: &Tint) {
        self.bent(p, at, across, down, points, Some(from), t);
    }
    fn glow(&mut self, p: Pic, at: &Place, to: [f32; 4], c: Rgb, alpha: f32) {
        if let Some(view) = self.loaded.get(&p).map(|t| t.view.clone()) {
            self.square(at, to, [0., 0., 1., 1.], GLOW, Some(&view), &Numbers { ink: inked(c, alpha), ..Default::default() });
        }
    }
    fn gas(&mut self, pics: [Pic; 3], at: &Place, to: [f32; 4], t: f32, c: Rgb, white: Rgb, alpha: f32) {
        let mut all = pics.iter().map(|p| self.loaded.get(p).map(|t| t.view.clone()));
        let (Some(Some(glow)), Some(Some(place)), Some(Some(streaks))) = (all.next(), all.next(), all.next()) else { return };
        unsafe {
            self.context.PSSetShaderResources(1, Some(&[Some(place), Some(streaks)]));
            self.context.PSSetSamplers(1, Some(&[Some(self.smooth[1].clone())]));
        }
        // One dot of the screen, as a part of how tall the picture is.
        let dot = 1. / (to[3] * at.c.hypot(at.d)).abs().max(1.);
        let n = Numbers {
            rows: [[c.0, c.1, c.2, 0.], [white.0, white.1, white.2, 0.], [0.; 4]],
            ink: [0., 0., 0., alpha],
            shape: [dot, 0., 0., 0.],
            lamp: [t, 0., 0., 0.],
            ..Default::default()
        };
        self.square(at, to, [0., 0., 1., 1.], HOLE, Some(&glow), &n);
    }
    fn oval(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, c: Rgb, alpha: f32) {
        self.ring(at, x, y, rx, ry, 0., c, alpha);
    }
    fn ring(&mut self, at: &Place, x: f32, y: f32, rx: f32, ry: f32, line: f32, c: Rgb, alpha: f32) {
        if alpha < 0.002 || rx <= 0. || ry <= 0. {
            return;
        }
        let k = at.a.hypot(at.b);
        let more = 1.5 / k + line / 2.;
        let n = Numbers { ink: inked(c, alpha), shape: [rx, ry, 0., line], screen: [0., 0., 0., k], lamp: [0., 0., 0., 1.], ..Default::default() };
        self.square(&at.shift(x, y), [-rx - more, -ry - more, (rx + more) * 2., (ry + more) * 2.], [0.; 4], PLAIN, None, &n);
    }
    fn crescent(&mut self, at: &Place, x: f32, y: f32, size: f32, off: (f32, f32), r: f32, c: Rgb, alpha: f32) {
        let k = at.a.hypot(at.b);
        let w = size + 1.5 / k;
        let n =
            Numbers { ink: inked(c, alpha), shape: [size, size, 0., 0.], screen: [0., 0., 0., k], lamp: [off.0, off.1, r, 2.], ..Default::default() };
        self.square(&at.shift(x, y), [-w, -w, w * 2., w * 2.], [0.; 4], PLAIN, None, &n);
    }
    fn fade(&mut self, at: &Place, to: [f32; 4], c: Rgb, top: f32, low: f32) {
        let (hw, hh) = (to[2] / 2., to[3] / 2.);
        let n = Numbers { ink: inked(c, 1.), shape: [hw, hh, top, low], lamp: [0., 0., 0., 3.], ..Default::default() };
        self.square(&at.shift(to[0] + hw, to[1] + hh), [-hw, -hh, hw * 2., hh * 2.], [0.; 4], PLAIN, None, &n);
    }
    fn ribbon(&mut self, at: &Place, points: &[[f32; 2]], line: f32, closed: bool, c: Rgb, alpha: f32) {
        let n = points.len();
        if n < 2 || alpha < 0.002 {
            return;
        }
        let k = at.a.hypot(at.b);
        let half = line / 2. + 1. / k;
        let away = |a: [f32; 2], b: [f32; 2]| {
            let (x, y) = (b[0] - a[0], b[1] - a[1]);
            let l = x.hypot(y).max(1e-6);
            (-y / l, x / l)
        };
        let count = if closed { n + 1 } else { n };
        let mut corners = Vec::with_capacity(count * 2);
        for j in 0..count {
            let i = j % n;
            let p = points[i];
            let before = if i > 0 { Some(points[i - 1]) } else { closed.then(|| points[n - 1]) };
            let after = if i + 1 < n { Some(points[i + 1]) } else { closed.then(|| points[0]) };
            let a = before.map(|b| away(b, p));
            let b = after.map(|b| away(p, b));
            let (a, b) = (a.or(b).unwrap(), b.or(a).unwrap());
            // At a corner it leans half way between the two, and a little further out to stay as wide.
            let (x, y) = (a.0 + b.0, a.1 + b.1);
            let l = x.hypot(y).max(0.2);
            let (x, y) = (x / l, y / l);
            let out = half / (x * a.0 + y * a.1).max(0.4);
            for side in [-1., 1.] {
                let (px, py) = at.of(p[0] + x * out * side, p[1] + y * out * side);
                corners.push(Corner { at: [px, py], on: [0.; 2], here: [half * side, 0.] });
            }
        }
        let Some(first) = self.put(&corners) else { return };
        let n = Numbers { ink: inked(c, alpha), shape: [line / 2., 0., 0., 0.], screen: [0., 0., 0., k], ..Default::default() };
        if self.set(THREAD, None, false, &n) {
            unsafe {
                self.context.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
                self.context.Draw(corners.len() as u32, first);
            }
        }
    }
    fn sheet(&mut self) {
        let (w, h) = self.size;
        if self.sheets.len() == self.deep {
            let made = || -> Result<Sheet> {
                let t = self.blank(w, h)?;
                let (mut target, mut view) = (None, None);
                unsafe {
                    self.device.CreateRenderTargetView(&t, None, Some(&mut target))?;
                    self.device.CreateShaderResourceView(&t, None, Some(&mut view))?;
                }
                Ok(Sheet { target: target.unwrap(), view: view.unwrap() })
            };
            // Without one, everything's drawn straight onto the screen, and nothing's done to it.
            let Ok(s) = made() else { return };
            self.sheets.push(s);
        }
        self.deep += 1;
        self.bound = false;
        unsafe {
            self.context.PSSetShaderResources(0, Some(&[None]));
            self.context.ClearRenderTargetView(&self.sheets[self.deep - 1].target, &[0.; 4]);
        }
    }
    fn lay(&mut self, at: &Place, fx: &Fx) {
        if self.deep == 0 {
            return;
        }
        self.deep -= 1;
        self.bound = false;
        let view = self.sheets[self.deep].view.clone();
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        let mut n = Numbers { rows: [[at.a / w, at.d / h, at.x / w, at.y / h], [0.; 4], [0.; 4]], ..Default::default() };
        let shade = match *fx {
            Fx::Bend { x, y, much } => {
                n.lamp = [x, y, much, 0.];
                BEND
            }
            Fx::Ripple { rings, n: count } => {
                n.rings = rings;
                n.lamp[0] = count as f32;
                RIPPLE
            }
            Fx::Swell { t, foot, much, alive } => {
                n.lamp = [t, foot, much, alive];
                SWELL
            }
            Fx::Dust { gone } => {
                n.lamp[0] = gone;
                DUST
            }
        };
        self.square(at, [-at.x / at.a, -at.y / at.d, w / at.a, h / at.d], [0., 0., 1., 1.], shade, Some(&view), &n);
    }
    fn block(&mut self, at: &Place, to: [f32; 4], round: f32, line: f32, c: Rgb, alpha: f32) {
        if to[2] <= 0. || to[3] <= 0. || alpha <= 0. {
            return;
        }
        let k = at.a.hypot(at.b);
        let more = 1.5 / k;
        let (hw, hh) = (to[2] / 2., to[3] / 2.);
        let n = Numbers { ink: inked(c, alpha), shape: [hw, hh, round.min(hw).min(hh), line], screen: [0., 0., 0., k], ..Default::default() };
        self.square(&at.shift(to[0] + hw, to[1] + hh), [-hw - more, -hh - more, (hw + more) * 2., (hh + more) * 2.], [0.; 4], PLAIN, None, &n);
    }
    fn trees(&mut self, at: &Place, row: usize, to: [f32; 4], moon: Rgb, lamps: &[Lamp]) {
        let p = pics::pic(["forest/back_moon", "forest/mid_moon", "forest/front_moon"][row]);
        let Some(view) = self.loaded.get(&p).map(|t| t.view.clone()) else { return };
        self.square(at, to, [0., 0., 1., 1.], MOON, Some(&view), &Numbers { ink: inked(moon, 1.), ..Default::default() });
        for l in lamps {
            // Only as far as the light reaches.
            let (x0, y0) = ((l.x - 158.).max(to[0]), (l.y - 237.).max(to[1]));
            let (x1, y1) = ((l.x + 158.).min(to[0] + to[2]), (l.y + 237.).min(to[1] + to[3]));
            if x1 <= x0 || y1 <= y0 {
                continue;
            }
            let (u, v) = (|x: f32| (x - to[0]) / to[2], |y: f32| (y - to[1]) / to[3]);
            let n = Numbers { ink: inked(l.tint, 1.), lamp: [l.x, l.y, l.power[row], 0.], ..Default::default() };
            self.square(at, [x0, y0, x1 - x0, y1 - y0], [u(x0), v(y0), u(x1), v(y1)], SHINE, Some(&view), &n);
        }
    }

    fn set(&mut self, text: &str, font: Font, size: f32, wrap: Option<f32>) -> Card {
        let key = (text.to_string(), font, size.to_bits(), wrap.map_or(0, f32::to_bits), 0);
        if let Some(c) = self.written.get(&key).and_then(|id| self.cards.get_mut(id)) {
            c.used = self.frame;
            return c.card;
        }
        let Ok(w) = self.lay_out(text, font, size, wrap) else { return Card::default() };
        let card = w.card;
        self.cards.insert(self.next, w);
        self.written.insert(key, self.next);
        self.next += 1;
        card
    }
    fn outline(&mut self, text: &str, font: Font, size: f32, line: f32) -> Card {
        let key = (text.to_string(), font, size.to_bits(), 0, line.to_bits());
        if let Some(c) = self.written.get(&key).and_then(|id| self.cards.get_mut(id)) {
            c.used = self.frame;
            return c.card;
        }
        let Ok(mut w) = self.lay_out(text, font, size, None) else { return Card::default() };
        let codes: Vec<u32> = text.chars().map(|c| c as u32).collect();
        let mut signs = vec![0u16; codes.len()];
        let px = size * self.k;
        let wide = self.face(font).and_then(|f| {
            unsafe { f.GetGlyphIndices(codes.as_ptr(), codes.len() as u32, signs.as_mut_ptr())? };
            self.steps(&f, &signs, px)
        });
        if let Ok(all) = wide {
            w.card.w = all.iter().sum::<f32>() / self.k;
            w.line = Some((codes, font, px, line * self.k));
        }
        let card = w.card;
        self.cards.insert(self.next, w);
        self.written.insert(key, self.next);
        self.next += 1;
        card
    }
    fn card(&mut self, c: &Card, at: &Place, first: u32, last: u32, x: f32, y: f32, colour: Rgb, alpha: f32) {
        if self.ink(c.id).is_none() {
            return;
        }
        let Some(w) = self.cards.get_mut(&c.id) else { return };
        w.used = self.frame;
        let Some(t) = &w.texture else { return };
        let (view, tw, th) = (t.view.clone(), t.wide, t.high);
        let n = w.lines.len();
        let (first, last) = (first as usize, (last as usize).min(n));
        if first >= last {
            return;
        }
        // The very first and last lines get the room around the edge as well.
        let edge = EDGE as f32;
        let top = if first == 0 { 0. } else { w.lines[first].0 + edge };
        let low = if last == n { th } else { w.lines[last - 1].1 + edge };
        let k = self.k;
        let to = [x - edge / k, y + (top - edge) / k, tw / k, (low - top) / k];
        self.square(at, to, [0., top / th, 1., low / th], WORDS, Some(&view), &Numbers { ink: inked(colour, alpha), ..Default::default() });
    }
    fn between(&mut self, heights: Option<(f32, f32)>) {
        self.bind();
        let (w, h) = self.size;
        let (t, b) = heights.map_or((0, h as i32), |(t, b)| (t as i32, b.ceil() as i32));
        unsafe { self.context.RSSetScissorRects(Some(&[RECT { left: 0, top: t, right: w as i32, bottom: b }])) };
    }
}

impl Drop for Gpu {
    fn drop(&mut self) {
        if !self.ready.is_invalid() {
            unsafe {
                let _ = CloseHandle(self.ready);
            }
        }
    }
}
