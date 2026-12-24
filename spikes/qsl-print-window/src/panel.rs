//! Okno drukowania jako arkusz okna iced.

use std::cell::RefCell;
use std::ffi::c_void;

use iced::window::raw_window_handle::RawWindowHandle;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSPrintInfo, NSPrintOperation, NSPrintPanelOptions, NSView, NSWindow};
use objc2_foundation::{NSCopying, NSData, NSObject, NSSize};
use objc2_pdf_kit::{PDFDocument, PDFPrintScalingMode};

type Done = Box<dyn FnOnce(bool)>;

pub struct Ivars {
    done: RefCell<Option<Done>>,
}

define_class!(
    // SAFETY: NSObject nie stawia wymagań podklasom, a klasa nie ma Drop.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "SpikePrintDelegate"]
    #[ivars = Ivars]
    struct Delegate;

    impl Delegate {
        #[unsafe(method(printOperationDidRun:success:contextInfo:))]
        fn did_run(&self, operation: &NSPrintOperation, success: bool, _context: *mut c_void) {
            println!("       wynik {success}, rodzaj zlecenia: {}", operation.printInfo().jobDisposition());
            if let Some(done) = self.ivars().done.take() {
                done(success);
            }
            // Operacja nie zatrzymuje delegata.
            DELEGATE.with(|d| d.borrow_mut().take());
        }
    }
);

thread_local! {
    static DELEGATE: RefCell<Option<Retained<Delegate>>> = const { RefCell::new(None) };
}

fn ns_window(w: &dyn iced::window::Window) -> Result<Retained<NSWindow>, String> {
    let handle = w.window_handle().map_err(|e| e.to_string())?;
    let RawWindowHandle::AppKit(h) = handle.as_raw() else { return Err("nie AppKit".into()) };
    // SAFETY: uchwyt wskazuje żywy NSView, a wywołanie jest w wątku głównym.
    let view: &NSView = unsafe { h.ns_view.cast().as_ref() };
    view.window().ok_or("widok bez okna".into())
}

pub fn show(w: &dyn iced::window::Window, pdf: &[u8], done: impl FnOnce(bool) + 'static) -> Result<(), String> {
    let mtm = MainThreadMarker::new().ok_or("nie wątek główny")?;
    let window = ns_window(w)?;
    // SAFETY: poprawne dane i wątek główny.
    let doc = unsafe { PDFDocument::initWithData(PDFDocument::alloc(), &NSData::with_bytes(pdf)) }.ok_or("PDFKit nie odczytał pliku")?;
    let info = NSPrintInfo::sharedPrintInfo().copy();
    info.setPaperSize(NSSize::new(595.2756, 841.8898));
    // SAFETY: jak wyżej.
    let operation = unsafe { doc.printOperationForPrintInfo_scalingMode_autoRotate(Some(&info), PDFPrintScalingMode::PageScaleNone, false, mtm) }
        .ok_or("PDFKit nie utworzył wydruku")?;
    operation.printPanel().setOptions(NSPrintPanelOptions::ShowsCopies | NSPrintPanelOptions::ShowsPreview);
    let this = Delegate::alloc(mtm).set_ivars(Ivars { done: RefCell::new(Some(Box::new(done))) });
    // SAFETY: `init` klasy NSObject.
    let delegate: Retained<Delegate> = unsafe { msg_send![super(this), init] };
    let object: &AnyObject = &delegate;
    // SAFETY: delegat ma metodę o tym podpisie i żyje do jej wywołania.
    unsafe {
        operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
            &window,
            Some(object),
            Some(sel!(printOperationDidRun:success:contextInfo:)),
            std::ptr::null_mut(),
        );
    }
    DELEGATE.with(|d| *d.borrow_mut() = Some(delegate.clone()));
    Ok(())
}

/// Rezygnacja jak przyciskiem (tylko w próbie).
pub fn cancel(w: &dyn iced::window::Window) {
    let Ok(window) = ns_window(w) else { return };
    match window.attachedSheet() {
        Some(sheet) => window.endSheet_returnCode(&sheet, 0),
        None => println!("       okno nie ma arkusza"),
    }
}
