//! Printing: where a page lands on paper, sheet by sheet, and the drawing of one sheet.
//!
//! A page prints on sheets of the paper its `Print Properties` cells name, cut into tiles when it is longer than a sheet.
//! [`plan_page`], [`plan_view`] (**Current View**) and [`plan_job`] work out the sheets, and [`Sheet::shapes`] marks a
//! sheet of **Print Selection**. [`Renderer::render_sheet`] (the preview's pixels) and [`draw_sheet`] (a PDF
//! writer's vectors) draw one sheet from the same plan through the same walk, so a preview shows what the printer is given. A sheet is the
//! page as the PDF export draws it, on no paper, with non-printing shapes left off. Each choice that no specification settles is marked
//! **ours** on the item it shapes.

mod cut;
mod header_footer;
mod job_plan;
mod orientation;
mod print_color;
mod print_error;
mod sheet;
mod way;

pub use cut::Cut;
pub use header_footer::PrintFields;
pub use job_plan::{JobPlan, Run};
pub use orientation::Orientation;
pub use print_color::PrintColor;
pub use print_error::PrintError;
pub use sheet::Sheet;
pub use way::{SHEET_TOLERANCE, Way};

use std::sync::Arc;

use diacraft_doc::{Document, SheetRef};
use kurbo::{Affine, BezPath, Rect};

use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::{MAX_VIEW_PIXELS, MAX_VIEW_SIDE};
use crate::frames::skips::{SkipKind, Skipped, Skips};
use crate::output::export::{ExportError, export_limits};
use crate::painting::effects::gray::Grayed;
use crate::painting::target::Target;
use crate::{Limits, PageId, Rendered, Renderer, page_paper_size};

/// The most sheets one page takes. A page of 100 sheets is a wall; this is a drawing 32 sheets wide and 32 tall. A print past this or
/// [`MAX_SHEETS_PER_JOB`] or [`MAX_PAGES_PER_JOB`] is refused in words, not cut short: a print with sheets missing is worse than none.
pub const MAX_SHEETS_PER_PAGE: u64 = 1_024;

/// The most sheets in one print, whatever the pages: each sheet is a walk of its page, so the cost is the sheets times the shapes.
pub const MAX_SHEETS_PER_JOB: usize = 4_096;

/// The most pages in one print.
pub const MAX_PAGES_PER_JOB: usize = 1_024;

/// The paper a code that is not in [`PAPERS`] prints on: US Letter (**ours**, as a new drawing's page is Letter). Files hold such
/// codes: 0, 256 and 32767.
pub const DEFAULT_PAPER: u32 = 1;

/// The least printable width or height a sheet may be left with after its margins, in inches. Margins that leave less print nothing.
pub const MIN_PRINTABLE_INCHES: f64 = 0.1;

/// A margin is read as at most this many inches; a number past it is a hostile file's, and no sheet is that large.
const MAX_MARGIN_INCHES: f64 = 1_000.0;

/// The papers whose size we know, by the Windows paper code `PaperKind` holds. **Source:** the codes and their sizes are
/// those of Microsoft's public `XlPaperSize` page (Excel VBA reference, which uses the Windows codes; read 2026-11-07) and, for the
/// loose North American and ISO sizes, the standards the names stand for (ISO 216; the Wikipedia article "Paper size", read 2026-11-07). B5
/// is the JIS size, the page's own B5 row giving A5's by mistake. Ledger is held upright as Tabloid is: the page lists it as 17 by 11, a
/// sheet turned. The sheet's way round is the page's `PrintPageOrientation`'s, not the paper's.
pub const PAPERS: &[Paper] = &[
    Paper { kind: 1, name: "Letter", width: 8.5, height: 11.0 },
    Paper { kind: 2, name: "Letter Small", width: 8.5, height: 11.0 },
    Paper { kind: 3, name: "Tabloid", width: 11.0, height: 17.0 },
    Paper { kind: 4, name: "Ledger", width: 11.0, height: 17.0 },
    Paper { kind: 5, name: "Legal", width: 8.5, height: 14.0 },
    Paper { kind: 6, name: "Statement", width: 5.5, height: 8.5 },
    Paper { kind: 7, name: "Executive", width: 7.25, height: 10.5 },
    Paper { kind: 8, name: "A3", width: mm(297.0), height: mm(420.0) },
    Paper { kind: 9, name: "A4", width: mm(210.0), height: mm(297.0) },
    Paper { kind: 10, name: "A4 Small", width: mm(210.0), height: mm(297.0) },
    Paper { kind: 11, name: "A5", width: mm(148.0), height: mm(210.0) },
    Paper { kind: 12, name: "B4 (JIS)", width: mm(257.0), height: mm(364.0) },
    Paper { kind: 13, name: "B5 (JIS)", width: mm(182.0), height: mm(257.0) },
    Paper { kind: 14, name: "Folio", width: 8.5, height: 13.0 },
    Paper { kind: 15, name: "Quarto", width: mm(215.0), height: mm(275.0) },
    Paper { kind: 16, name: "10 x 14 in", width: 10.0, height: 14.0 },
    Paper { kind: 17, name: "11 x 17 in", width: 11.0, height: 17.0 },
    Paper { kind: 18, name: "Note", width: 8.5, height: 11.0 },
    Paper { kind: 24, name: "C sheet", width: 17.0, height: 22.0 },
    Paper { kind: 25, name: "D sheet", width: 22.0, height: 34.0 },
    Paper { kind: 26, name: "E sheet", width: 34.0, height: 44.0 },
];

/// US Letter, the paper of last resort. `PAPERS` always holds it, and the fallback is a literal so that no lookup can fail.
const LETTER: Paper = Paper { kind: 1, name: "Letter", width: 8.5, height: 11.0 };

/// A kind of paper: the code `PaperKind` holds, its name, and its size when held upright.
#[derive(Debug, PartialEq)]
pub struct Paper {
    pub kind: u32,
    pub name: &'static str,
    /// Inches across, upright: at most `height`.
    pub width: f64,
    pub height: f64,
}

/// What a page's `Print Properties` cells say. Each field is read as the sheet holds it, with a
/// missing or hostile cell turned into the value the root style holds, so a setup is always one a plan can use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrintSetup {
    /// `PaperKind`.
    pub paper_kind: u32,
    /// `PrintPageOrientation` as the cell holds it: 0 as the printer is set (and 0 when the page holds none), 1 upright, 2 sideways.
    pub orientation_code: i64,
    /// `PageLeftMargin` and the three below it, 0.25 inch in the root style: inches on the sheet as it comes out of the printer, at
    /// whatever scale the page prints. Nothing is cut at them: they set the band two
    /// neighbouring sheets share, a fit's scale and the border a preview shows ([`Sheet::printable`]).
    pub left: f64,
    pub right: f64,
    pub top: f64,
    pub bottom: f64,
    pub centre_x: bool,
    pub centre_y: bool,
    /// `OnPage`: fit the page to `PagesX` by `PagesY` sheets and ignore `ScaleX`.
    pub fit: bool,
    /// A count of 0 is read as 1 (**ours**). With `fit`, only the sheets the page's proportions need are used.
    pub pages_x: u32,
    pub pages_y: u32,
    /// The scale without `fit`; one not above 0 reads as 1.
    pub scale_x: f64,
    /// Read and not used (**ours**): the reference documentation says the two scales are always equal, and no file differs.
    pub scale_y: f64,
    /// `PrintGrid`: read and kept for Page Setup's box; no print draws the grid.
    pub print_grid: bool,
}

/// How one page prints.
#[derive(Clone, Debug, PartialEq)]
pub struct PagePlan {
    pub page: PageId,
    pub name: Arc<str>,
    pub setup: PrintSetup,
    /// The paper the sheets are (an unknown code is Letter) and whether the code was found.
    pub paper: &'static Paper,
    pub paper_known: bool,
    pub orientation: Orientation,
    /// The sheet in inches as it comes out, across and down.
    pub sheet_size: (f64, f64),
    /// A sheet inside its margins, across and down.
    pub printable_size: (f64, f64),
    /// The page's size on paper at scale 1 (its width and height times the drawing scale), and the scale it prints at.
    pub page_size: (f64, f64),
    pub scale: f64,
    /// The tiles across and down.
    pub across: u32,
    pub down: u32,
    /// The sheets in tile order, left to right and then down like the lines of a page of text (**ours**: no specification gives it).
    pub sheets: Vec<Sheet>,
    /// **Current View**: the part of the page the print keeps, in page paper inches (y up), cut to the page ([`plan_view`]). `None`: the
    /// whole page.
    pub area: Option<Rect>,
}

impl PrintSetup {
    /// The setup of `page`, or `None` for a page the document lacks.
    pub fn of(doc: &Document, page: PageId) -> Option<PrintSetup> {
        doc.page(page)?;
        let mut ctx = eval_ctx();
        let cx = Cx::new(doc, &mut ctx);
        let sheet = SheetRef::Page(page);
        let margin = |name: &str| {
            let n = cx.num_or(&sheet, name, 0.25);
            if n.is_finite() { n.clamp(0.0, MAX_MARGIN_INCHES) } else { 0.25 }
        };
        let count = |name: &str| {
            let n = cx.num_or(&sheet, name, 1.0);
            if n.is_finite() { n.round().clamp(1.0, MAX_SHEETS_PER_PAGE as f64) as u32 } else { 1 }
        };
        let scale = |name: &str| {
            let n = cx.num_or(&sheet, name, 1.0);
            if n.is_finite() && n > 0.0 { n } else { 1.0 }
        };
        let code = |name: &str, default: f64| {
            let n = cx.num_or(&sheet, name, default);
            if n.is_finite() { n.round() as i64 } else { default as i64 }
        };
        Some(PrintSetup {
            paper_kind: u32::try_from(code("PaperKind", f64::from(DEFAULT_PAPER))).unwrap_or(DEFAULT_PAPER),
            orientation_code: code("PrintPageOrientation", 0.0),
            left: margin("PageLeftMargin"),
            right: margin("PageRightMargin"),
            top: margin("PageTopMargin"),
            bottom: margin("PageBottomMargin"),
            centre_x: cx.flag(&sheet, "CenterX", false),
            centre_y: cx.flag(&sheet, "CenterY", false),
            fit: cx.flag(&sheet, "OnPage", false),
            pages_x: count("PagesX"),
            pages_y: count("PagesY"),
            scale_x: scale("ScaleX"),
            scale_y: scale("ScaleY"),
            print_grid: cx.flag(&sheet, "PrintGrid", false),
        })
    }

    /// The sheet's way round for a page of `page` inches across and down: sideways for 2, upright for 1, and for anything else (0, a missing cell,
    /// a number no list has) the way the page itself is held, landscape when it is wider than tall. That last is **ours** and Auto Size's
    /// (`draw::page_setup`), so the sheets a page grows by are the sheets it prints on, and a new drawing prints on one
    /// landscape sheet. Once the cell says 1 the page is never turned to fit: a landscape page on upright paper takes two sheets across.
    pub fn orientation(&self, page: (f64, f64)) -> Orientation {
        match self.orientation_code {
            2 => Orientation::Landscape,
            1 => Orientation::Portrait,
            _ if page.0 > page.1 => Orientation::Landscape,
            _ => Orientation::Portrait,
        }
    }
}

impl Renderer {
    /// How the sheets this renderer draws from now on show their colours: [`Renderer::render_sheet`] and [`draw_sheet`] follow it, and a page
    /// drawn for the screen or an export never does. [`PrintColor::Color`] until it is set.
    pub fn set_print_color(&mut self, color: PrintColor) {
        self.print_color = color;
    }

    /// How the sheets this renderer draws show their colours.
    pub fn print_color(&self) -> PrintColor {
        self.print_color
    }

    /// Draws `sheet` of a print as pixels at `px_per_inch`: the sheet's size, rounded up, with its page where the plan puts it, out to the
    /// sheet's edges. The paper is not drawn (the sheet is transparent where nothing is), so a preview lays its own white
    /// under it. Drawn within the renderer's own limits and cancel, as [`Renderer::render`] is; the walk is the print's (see the module
    /// documentation). In black and white ([`Renderer::set_print_color`]) each pixel is the grey of the colour sheet's: the luma is a weighted
    /// mean, so that is what turning each colour before blending gives, and a shadow keeps its blur. Never panics: a view that is too large or
    /// a bug in drawing is in [`Rendered::skipped`].
    pub fn render_sheet(&mut self, doc: &Document, sheet: &Sheet, px_per_inch: f64) -> Rendered {
        if !(px_per_inch.is_finite() && px_per_inch > 0.0) {
            return Rendered::refused("a resolution that is not a positive number".to_owned());
        }
        let (w, h) = ((sheet.width * px_per_inch).ceil(), (sheet.height * px_per_inch).ceil());
        if !(w.is_finite() && h.is_finite() && w >= 1.0 && h >= 1.0 && w <= f64::from(MAX_VIEW_SIDE) && h <= f64::from(MAX_VIEW_SIDE)) {
            return Rendered::refused(format!("a sheet of {} by {} pixels", w, h));
        }
        if (w as u64).saturating_mul(h as u64) > MAX_VIEW_PIXELS {
            return Rendered::refused(format!("a sheet of {} by {} pixels", w as u64, h as u64));
        }
        let (Ok(pw), Ok(ph)) = (u16::try_from(w as u64), u16::try_from(h as u64)) else {
            return Rendered::refused("a sheet too wide for the rasteriser".to_owned());
        };
        let coeffs = sheet.to_sheet.as_coeffs();
        if !coeffs.iter().all(|c| c.is_finite()) {
            return Rendered::refused("a sheet placed by numbers that are not numbers".to_owned());
        }
        let (width, height) = (u32::from(pw), u32::from(ph));
        let blank = || vec![0u8; (width as usize).saturating_mul(height as usize).saturating_mul(4)];
        if doc.page(sheet.page).is_none() {
            let mut skips = Skips::default();
            skips.note(SkipKind::NoSuchPage, || format!("page {}", sheet.page));
            return Rendered { rgba_premul: blank(), width, height, skipped: skips.into_list() };
        }
        let to_px = Affine::scale(px_per_inch) * sheet.to_sheet;
        let kept_only = std::mem::replace(&mut self.only, only_of(sheet));
        let (kept_paper, kept_print) = (self.paper, self.print);
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.paper = None;
            self.print = true;
            let drawn = self.rasterise(doc, sheet.page, pw, ph, to_px, Some(sheet));
            self.paper = kept_paper;
            self.print = kept_print;
            drawn.map(|(mut pixels, skips)| {
                if !skips.has(SkipKind::Cancelled) && self.print_color == PrintColor::Grayscale {
                    diacraft_color::gray_pixels(&mut pixels);
                }
                (pixels, skips)
            })
        }));
        // A print of a selection draws its own shapes; the next sheet is drawn as the caller set the renderer, after a panic too.
        self.only = kept_only;
        let bug = match drawn {
            Ok(Ok((rgba_premul, skips))) => return Rendered { rgba_premul, width, height, skipped: skips.into_list() },
            Ok(Err(words)) => words,
            Err(_) => "a sheet that met a bug".to_owned(),
        };
        self.caches.clear();
        self.share_caches.clear();
        // The flags a panic left set are put back: the next sheet is drawn as the caller set the renderer.
        self.paper = kept_paper;
        self.print = kept_print;
        let mut skips = Skips::default();
        skips.note(SkipKind::Recovered, || bug);
        Rendered { rgba_premul: blank(), width, height, skipped: skips.into_list() }
    }
}

const fn mm(n: f64) -> f64 {
    n / 25.4
}

/// The paper a code names, if it is in [`PAPERS`].
pub fn paper(kind: u32) -> Option<&'static Paper> {
    PAPERS.iter().find(|p| p.kind == kind)
}

/// Works out how `page` prints, by the rules on [`PrintSetup`], [`Cut`] and [`Way`].
pub fn plan_page(doc: &Document, page: PageId) -> Result<PagePlan, PrintError> {
    let mut plan = untiled(doc, page)?;
    let (pw, ph) = plan.page_size;
    tile(&mut plan, Rect::new(0.0, 0.0, pw, ph))?;
    Ok(plan)
}

/// The plan of `page`'s paper, margins and scale, with no sheets yet: what [`tile`] cuts into sheets.
fn untiled(doc: &Document, page: PageId) -> Result<PagePlan, PrintError> {
    let found = doc.page(page).ok_or(PrintError::NoSuchPage(page))?;
    let name = Arc::clone(&found.name);
    let (pw, ph) = page_paper_size(doc, page).ok_or_else(|| PrintError::NoPageSize { name: name.to_string() })?;
    let setup = PrintSetup::of(doc, page).ok_or(PrintError::NoSuchPage(page))?;
    let known = paper(setup.paper_kind);
    let paper = known.unwrap_or(&LETTER);
    let orientation = setup.orientation((pw, ph));
    let (sw, sh) = match orientation {
        Orientation::Portrait => (paper.width, paper.height),
        Orientation::Landscape => (paper.height, paper.width),
    };
    let (printable_w, printable_h) = (sw - setup.left - setup.right, sh - setup.top - setup.bottom);
    if !(printable_w >= MIN_PRINTABLE_INCHES && printable_h >= MIN_PRINTABLE_INCHES) {
        return Err(PrintError::NoPrintableArea { name: name.to_string(), width: printable_w.max(0.0), height: printable_h.max(0.0) });
    }
    let scale = Cut::new((sw, sh), &setup).scale((pw, ph), &setup);
    if !(scale.is_finite() && scale > 0.0) {
        return Err(PrintError::NoPageSize { name: name.to_string() });
    }
    Ok(PagePlan {
        page,
        name,
        setup,
        paper,
        paper_known: known.is_some(),
        orientation,
        sheet_size: (sw, sh),
        printable_size: (printable_w, printable_h),
        page_size: (pw, ph),
        scale,
        across: 1,
        down: 1,
        sheets: Vec::new(),
        area: None,
    })
}

/// Cuts `extent` (page paper inches, y up) of the page of `plan` into the plan's tiles, at its scale, and sets its sheets: the top left corner
/// of `extent` lands at the top left corner of the first sheet, or the extent is centred on the span its sheets hold together when the page says
/// so. The whole page is the extent of a page's print, and the part in view a view's.
fn tile(plan: &mut PagePlan, extent: Rect) -> Result<(), PrintError> {
    let (scale, setup) = (plan.scale, &plan.setup);
    let (sw, sh) = plan.sheet_size;
    let cut = Cut::new((sw, sh), setup);
    let (dw, dh) = (extent.width() * scale, extent.height() * scale);
    if !(dw.is_finite() && dh.is_finite() && dw > 0.0 && dh > 0.0) {
        return Err(PrintError::NoPageSize { name: plan.name.to_string() });
    }
    let (across, down) = cut.sheets((extent.width(), extent.height()), scale);
    let needed = across.saturating_mul(down);
    if needed > MAX_SHEETS_PER_PAGE {
        return Err(PrintError::TooManySheets { name: plan.name.to_string(), needed });
    }
    // Both counts are at most the cap now: their product is, and neither is 0.
    let (across, down) = (u32::try_from(across).unwrap_or(1), u32::try_from(down).unwrap_or(1));
    let ox = if setup.centre_x { (cut.across.covered(across) - dw) / 2.0 } else { 0.0 };
    let oy = if setup.centre_y { (cut.down.covered(down) - dh) / 2.0 } else { 0.0 };
    let printable = Rect::new(setup.left, setup.top, sw - setup.right, sh - setup.bottom);
    let area = plan.area;
    let mut sheets = Vec::with_capacity(usize::try_from(needed).unwrap_or(1));
    for row in 0..down {
        for col in 0..across {
            // A point of the page, y up, lands on its tile's sheet, y down: the extent's left edge at the sheet's left edge and its top at the
            // sheet's top, and each next tile a step further along.
            let tx = ox - extent.x0 * scale - f64::from(col) * cut.across.step();
            let ty = oy + extent.y1 * scale - f64::from(row) * cut.down.step();
            sheets.push(Sheet {
                page: plan.page,
                number: sheets.len(),
                index: sheets.len(),
                col,
                row,
                width: sw,
                height: sh,
                printable,
                to_sheet: Affine::new([scale, 0.0, 0.0, -scale, tx, ty]),
                area,
                shapes: None,
                labels: None,
            });
        }
    }
    plan.across = across;
    plan.down = down;
    plan.sheets = sheets;
    Ok(())
}

/// Works out how **the part `area` of `page`** prints (**Current View**): `area` is in page paper
/// inches from the page's lower left corner (y up), what the window shows of the page. It is cut to the page, so a view that shows the whole
/// page and the room round it prints as the page does (**ours**). The part prints on the page's paper, held the page's way, **at the page's own
/// print scale** (**ours**: the part is as large on paper as it is in a print of the whole page), from the paper's top left corner (or centred,
/// when the page says so), on as many sheets as it needs. Nothing outside it is drawn ([`Sheet::area`]). A part that shows none of the page, or
/// is not a rectangle of numbers, is refused in words.
pub fn plan_view(doc: &Document, page: PageId, area: Rect) -> Result<PagePlan, PrintError> {
    // Only the part in view is cut into sheets: a page too large to print whole prints its part.
    let mut plan = untiled(doc, page)?;
    let (pw, ph) = plan.page_size;
    let finite = [area.x0, area.y0, area.x1, area.y1].iter().all(|n| n.is_finite());
    let cut = area.abs().intersect(Rect::new(0.0, 0.0, pw, ph));
    if !(finite && cut.width() > 0.0 && cut.height() > 0.0) {
        return Err(PrintError::NothingInView { name: plan.name.to_string() });
    }
    plan.area = Some(cut);
    tile(&mut plan, cut)?;
    Ok(plan)
}

/// The pages a print of the whole drawing covers, in file order: the foreground pages, and not a page whose `UIVisibility` is 1 (**ours**: a
/// page that is hidden from the tabs is not one the person asked to print). A background page is printed behind the pages that use it and
/// not on its own.
pub fn printable_pages(doc: &Document) -> Vec<PageId> {
    let mut ctx = eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    doc.pages
        .iter()
        .filter(|p| !p.background)
        .filter(|p| !cx.flag(&SheetRef::Page(p.id), "UIVisibility", false))
        .map(|p| p.id)
        .take(MAX_PAGES_PER_JOB + 1)
        .collect()
}

/// Plans a print of `pages`, in the order given. Sheets are numbered through the whole print.
pub fn plan_job(doc: &Document, pages: &[PageId]) -> Result<JobPlan, PrintError> {
    if pages.is_empty() {
        return Err(PrintError::NothingToPrint);
    }
    if pages.len() > MAX_PAGES_PER_JOB {
        return Err(PrintError::TooLarge(format!("it has more than {MAX_PAGES_PER_JOB} pages")));
    }
    let mut plans = Vec::with_capacity(pages.len());
    let mut total = 0usize;
    for page in pages {
        let plan = plan_page(doc, *page)?;
        total = total.saturating_add(plan.sheets.len());
        if total > MAX_SHEETS_PER_JOB {
            return Err(PrintError::TooLarge(format!("it would take more than {MAX_SHEETS_PER_JOB} sheets of paper")));
        }
        plans.push(plan);
    }
    job_of(plans)
}

/// A print of the pages planned, in the order given (a page's plan from [`plan_page`] or [`plan_view`], its sheets cut or marked as a print
/// needs): the sheets are numbered through the whole print, and a print past [`MAX_PAGES_PER_JOB`] pages or [`MAX_SHEETS_PER_JOB`] sheets is
/// refused in words.
pub fn job_of(mut pages: Vec<PagePlan>) -> Result<JobPlan, PrintError> {
    if pages.is_empty() {
        return Err(PrintError::NothingToPrint);
    }
    if pages.len() > MAX_PAGES_PER_JOB {
        return Err(PrintError::TooLarge(format!("it has more than {MAX_PAGES_PER_JOB} pages")));
    }
    let mut total = 0usize;
    for plan in &mut pages {
        let first = total;
        total = total.saturating_add(plan.sheets.len());
        if total > MAX_SHEETS_PER_JOB {
            return Err(PrintError::TooLarge(format!("it would take more than {MAX_SHEETS_PER_JOB} sheets of paper")));
        }
        for (i, sheet) in plan.sheets.iter_mut().enumerate() {
            sheet.number = first + i;
        }
    }
    Ok(JobPlan { pages })
}

/// `path` (a straight-sided path, in paper inches) cut to `rect`, as a stroke when `stroke` and as a fill when not: what a writer of one sheet of a
/// tiled page keeps of a long path, so that a polyline of thousands of points that crosses thirty tiles is not written whole on each. `None` when
/// the path has a curve in it, which is not cut. A dash pattern restarts where a cut stroke enters the rectangle, so a caller does not cut a
/// dashed one; and the join at the first point of a closed outline becomes a plain end when the cut leaves that point inside.
pub fn cut_to(path: &BezPath, rect: Rect, stroke: bool) -> Option<BezPath> {
    if stroke { crate::painting::clip::polyline(path, rect) } else { crate::painting::clip::polygon(path, rect) }
}

/// Draws `sheet` onto `target`. The target's `to_px` takes page paper inches (as every target's does) to its own units, so a caller makes
/// it the units to the inch times [`Sheet::to_sheet`], and its size is the sheet's. The print's walk is the export's (limits of an export,
/// no grid and no guides), on no paper (the printer's is the paper), with non-printing shapes and unprinted layers left off, and **clipped
/// to the sheet's paper** (and to the part in view of a print of a view), out to its edges. In black and white
/// ([`Renderer::set_print_color`]) the target is told every colour as its grey, and draws no blur (a blurred shadow is drawn sharp and said to be,
/// as a PDF's always is).
///
/// Left off: a shape with `NonPrinting` 1, a group with it whole with its members (**ours**: the cell is the group's), and a
/// shape whose listed layers all have `Print` 0. A layer's `Visible` does not count on paper: a
/// hidden layer with `Print` 1 prints.
///
/// Returns what was left out or drawn by a stand-in, as the export's list does. A bug in drawing is an error, since a sheet with a part
/// missing cannot say which.
pub fn draw_sheet<T: Target>(renderer: &mut Renderer, doc: &Document, sheet: &Sheet, target: &mut T) -> Result<Vec<Skipped>, ExportError> {
    draw_sheet_within(renderer, doc, sheet, target, export_limits())
}

/// As [`draw_sheet`], within `limits`.
pub fn draw_sheet_within<T: Target>(
    renderer: &mut Renderer,
    doc: &Document,
    sheet: &Sheet,
    target: &mut T,
    limits: Limits,
) -> Result<Vec<Skipped>, ExportError> {
    let (kept_limits, kept_paper, kept_print) = (renderer.limits(), renderer.paper(), renderer.print);
    renderer.set_limits(limits);
    renderer.set_paper(None);
    renderer.print = true;
    let kept_only = std::mem::replace(&mut renderer.only, only_of(sheet));
    let mark = target.mark();
    target.push_clip(&sheet.clip_in_page());
    let mut skipped = match renderer.print_color {
        PrintColor::Color => renderer.draw_onto(doc, sheet.page, target),
        PrintColor::Grayscale => renderer.draw_onto(doc, sheet.page, &mut Grayed::new(target)),
    };
    target.rewind(mark);
    let labels = if sheet.labels.is_some()
        && !skipped.iter().any(|skip| matches!(skip.kind, SkipKind::Recovered | SkipKind::NoSuchPage | SkipKind::Cancelled))
        && let Some(back) = sheet.sheet_to_page()
    {
        target.print_ink_bounds(back.transform_rect_bbox(Rect::new(0.0, 0.0, sheet.width, sheet.height)));
        let labels = match renderer.print_color {
            PrintColor::Color => renderer.paint_sheet_labels(doc, sheet, target),
            PrintColor::Grayscale => renderer.paint_sheet_labels(doc, sheet, &mut Grayed::new(target)),
        };
        target.rewind(mark);
        target.print_ink_bounds(sheet.clip_rect_in_page());
        Some(labels)
    } else {
        None
    };
    renderer.set_limits(kept_limits);
    renderer.set_paper(kept_paper);
    renderer.print = kept_print;
    renderer.only = kept_only;
    if let Some(labels) = labels {
        for note in labels.into_list() {
            if let Some(prior) = skipped.iter_mut().find(|prior| prior.kind == note.kind) {
                prior.count = prior.count.saturating_add(note.count);
            } else {
                skipped.push(note);
            }
        }
    }
    if let Some(bug) = skipped.iter().find(|s| s.kind == SkipKind::Recovered) {
        return Err(ExportError::Bug(bug.first.clone()));
    }
    if skipped.iter().any(|s| s.kind == SkipKind::NoSuchPage) {
        return Err(ExportError::NoSuchPage(sheet.page));
    }
    Ok(skipped)
}

/// The shapes a sheet of a print of a selection draws, sorted and once each, for the walk to look up ([`Sheet::shapes`]).
fn only_of(sheet: &Sheet) -> Option<Arc<[u32]>> {
    sheet.shapes.as_ref().map(|ids| {
        let mut sorted = ids.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        Arc::from(sorted)
    })
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/render/src/output/print/tests.rs"]
mod tests;
