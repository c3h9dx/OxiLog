//! Systemowe okno drukowania macOS z podglądem PDF (PDFKit).

use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSPrintInfo, NSPrintPanelOptions};
use objc2_foundation::{NSData, NSSize, NSString};
use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};

/// Pokazuje okno i czeka na wybór; `false`, gdy użytkownik zrezygnował albo druk się nie udał.
pub fn print(pdf: &[u8], (width, height): (f32, f32)) -> Result<bool, String> {
    let mtm = MainThreadMarker::new().ok_or("okno drukowania wymaga wątku głównego")?;
    // Program z terminala sam nie ma okien ani fokusu; w OxiLogu robi to już winit.
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Regular);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);

    // SAFETY: poprawne dane i wątek główny; PDFDocument kopiuje albo zatrzymuje NSData.
    let doc = unsafe { PDFDocument::initWithData(PDFDocument::alloc(), &NSData::with_bytes(pdf)) }.ok_or("PDFKit nie odczytał pliku")?;
    let info = NSPrintInfo::sharedPrintInfo();
    info.setPaperSize(NSSize::new(width.into(), height.into()));
    // SAFETY: jak wyżej.
    let operation = unsafe { doc.printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleNone, false, mtm) }
        .ok_or("PDFKit nie utworzył wydruku")?;
    operation.setJobTitle(Some(&NSString::from_str("OxiLog: kod QR na naklejce QSL")));
    // Bez pola skali: naklejki mają sens tylko w 100%.
    operation.printPanel().setOptions(
        NSPrintPanelOptions::ShowsCopies | NSPrintPanelOptions::ShowsPageRange | NSPrintPanelOptions::ShowsPaperSize | NSPrintPanelOptions::ShowsPreview,
    );
    Ok(operation.runOperation())
}
