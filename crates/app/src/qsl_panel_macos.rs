//! Systemowe okno drukowania macOS z podglądem PDF, podpięte do okna programu
//! (add-qsl-label-printing D5). Nie blokuje pętli zdarzeń; wynik przychodzi do delegata.

use std::cell::RefCell;
use std::ffi::c_void;

use iced::window::Window;
use iced::window::raw_window_handle::RawWindowHandle;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSPrintCancelJob, NSPrintInfo, NSPrintOperation, NSPrintPanelOptions, NSView, NSWindow};
use objc2_foundation::{NSCopying, NSData, NSObject, NSSize, NSString};
use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};

use crate::qsl_labels::{PAGE, mm};

/// `true` po wysłaniu do druku, `false` po rezygnacji.
pub type Outcome = Result<bool, String>;
type Done = Box<dyn FnOnce(Outcome)>;

struct Ivars {
    done: RefCell<Option<Done>>,
}

define_class!(
    // SAFETY: NSObject nie stawia wymagań podklasom, a klasa nie implementuje Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "OxiLogPrintDelegate"]
    #[ivars = Ivars]
    struct Delegate;

    impl Delegate {
        #[unsafe(method(printOperationDidRun:success:contextInfo:))]
        fn did_run(&self, operation: &NSPrintOperation, success: bool, _context: *mut c_void) {
            // SAFETY: stała systemu, ustawiona od startu programu.
            let cancelled = *operation.printInfo().jobDisposition() == *unsafe { NSPrintCancelJob };
            if let Some(done) = self.ivars().done.take() {
                done(if success || cancelled { Ok(success) } else { Err("the system could not print the document".into()) });
            }
            DELEGATE.with(|d| d.borrow_mut().take());
        }
    }
);

thread_local! {
    /// Operacja nie zatrzymuje delegata, więc żyje tutaj do wywołania.
    static DELEGATE: RefCell<Option<Retained<Delegate>>> = const { RefCell::new(None) };
}

fn ns_window(w: &dyn Window) -> Result<Retained<NSWindow>, String> {
    let handle = w.window_handle().map_err(|e| e.to_string())?;
    let RawWindowHandle::AppKit(h) = handle.as_raw() else { return Err("not an AppKit window".into()) };
    // SAFETY: uchwyt wskazuje żywy NSView okna, a `window::run` działa w wątku głównym.
    let view: &NSView = unsafe { h.ns_view.cast().as_ref() };
    view.window().ok_or("the view has no window".into())
}

/// Pokazuje okno drukowania; `done` dostaje wynik. Po błędzie `done` nie jest wywoływane.
pub fn show(w: &dyn Window, pdf: &[u8], done: impl FnOnce(Outcome) + 'static) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("not on the main thread")?;
    let window = ns_window(w)?;
    // SAFETY: poprawne dane, a PDFDocument zatrzymuje NSData.
    let doc = unsafe { PDFDocument::initWithData(PDFDocument::alloc(), &NSData::with_bytes(pdf)) }.ok_or("PDFKit could not read the document")?;
    // Kopia, żeby rozmiar papieru nie został w ustawieniach druku całego programu.
    let info = NSPrintInfo::sharedPrintInfo().copy();
    info.setPaperSize(NSSize::new(mm(PAGE.0).into(), mm(PAGE.1).into()));
    // SAFETY: wątek główny i poprawne `info`.
    let operation = unsafe { doc.printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleNone, false, mtm) }
        .ok_or("PDFKit could not create the print job")?;
    operation.setJobTitle(Some(&NSString::from_str("OxiLog QSL labels")));
    // Bez skali i zakresu stron: naklejki mają sens tylko w 100%, a przy części stron program nie
    // wiedziałby, które karty wydrukowano.
    operation.printPanel().setOptions(NSPrintPanelOptions::ShowsCopies | NSPrintPanelOptions::ShowsPreview);
    let this = Delegate::alloc(mtm).set_ivars(Ivars { done: RefCell::new(Some(Box::new(done))) });
    // SAFETY: `init` klasy NSObject.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(this), init] };
    DELEGATE.with(|d| *d.borrow_mut() = Some(delegate.clone()));
    let object: &AnyObject = &delegate;
    // SAFETY: delegat ma metodę o tym podpisie i żyje w `DELEGATE` do jej wywołania.
    unsafe {
        operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            &window,
            Some(object),
            Some(sel!(printOperationDidRun:success:contextInfo:)),
            std::ptr::null_mut(),
        );
    }
    Ok(())
}
