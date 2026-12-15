//! What leaves ArchiSim as drawings: plans and sheets as vector PDF (for
//! printing and sending) and as DXF (for those who go on in AutoCAD or
//! another CAD program), DXF drawings brought in as 2D drafting, and the
//! measurements as a BC3 budget.
//!
//! Both outputs start from the same SVG the screen shows
//! ([`archisim_plan`]), read into plain paths with usvg, so what is printed
//! is what is seen. The DXF also writes ArchiSim's own drafting natively
//! (lines, arcs, texts and hatches on their layers), as AutoCAD would.

pub mod bc3;
pub mod bc3_read;
pub mod dwg;
pub mod dxf;
pub mod dxf_read;
pub mod framing_dxf;
pub mod paths;
pub mod pdf;
pub mod png;
pub mod symbol;
pub mod xlsx;
