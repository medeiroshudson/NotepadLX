#![cfg(target_os = "macos")]

use std::ffi::{c_char, c_void, CStr};
use std::ptr;
use std::sync::OnceLock;

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Sel};
use objc2::{sel, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSApplicationDelegateReply, NSDocumentController, NSMenu, NSMenuItem,
};
use objc2_foundation::{NSArray, NSString, NSURL};
use tauri::{AppHandle, Manager, Wry};

use crate::recent::RecentState;

static APP_HANDLE: OnceLock<AppHandle<Wry>> = OnceLock::new();

#[cfg(target_arch = "aarch64")]
const OPEN_FILE_ENCODING: &CStr = c"B32@0:8@16@24";
#[cfg(not(target_arch = "aarch64"))]
const OPEN_FILE_ENCODING: &CStr = c"c32@0:8@16@24";

unsafe extern "C" {
    fn class_addMethod(
        cls: *const AnyClass,
        name: Sel,
        imp: *const c_void,
        types: *const c_char,
    ) -> bool;
}

pub fn install(app: &AppHandle) {
    let _ = APP_HANDLE.set(app.clone());
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let ns_app = objc2_app_kit::NSApplication::sharedApplication(mtm);
    let Some(delegate) = ns_app.delegate() else {
        return;
    };
    let delegate_obj: &AnyObject = delegate.as_ref();
    let cls = delegate_obj.class();

    let dock_menu: unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) -> *mut AnyObject =
        application_dock_menu;
    let clear_recent: unsafe extern "C" fn(*mut AnyObject, Sel, *mut AnyObject) =
        clear_recent_documents_action;
    let open_file: unsafe extern "C" fn(
        *mut AnyObject,
        Sel,
        *mut AnyObject,
        *const NSString,
    ) -> bool = application_open_file;
    let open_files: unsafe extern "C" fn(
        *mut AnyObject,
        Sel,
        *mut AnyObject,
        *const NSArray<NSString>,
    ) = application_open_files;

    add_method_if_missing(
        cls,
        sel!(applicationDockMenu:),
        dock_menu as *const () as *const c_void,
        c"@24@0:8@16",
    );
    add_method_if_missing(
        cls,
        sel!(notepadlxClearRecentDocuments:),
        clear_recent as *const () as *const c_void,
        c"v24@0:8@16",
    );
    add_method_if_missing(
        cls,
        sel!(application:openFile:),
        open_file as *const () as *const c_void,
        OPEN_FILE_ENCODING,
    );
    add_method_if_missing(
        cls,
        sel!(application:openFiles:),
        open_files as *const () as *const c_void,
        c"v32@0:8@16@24",
    );
}

fn add_method_if_missing(cls: &'static AnyClass, selector: Sel, imp: *const c_void, types: &CStr) {
    if cls.instance_method(selector).is_some() {
        return;
    }
    unsafe {
        class_addMethod(cls, selector, imp, types.as_ptr());
    }
}

unsafe extern "C" fn application_dock_menu(
    this: *mut AnyObject,
    _cmd: Sel,
    _sender: *mut AnyObject,
) -> *mut AnyObject {
    let Some(app) = APP_HANDLE.get() else {
        return ptr::null_mut();
    };
    let Some(mtm) = MainThreadMarker::new() else {
        return ptr::null_mut();
    };
    if this.is_null() {
        return ptr::null_mut();
    }

    let paths = app.state::<RecentState>().snapshot();
    if paths.is_empty() {
        return ptr::null_mut();
    }

    // macOS already lists recent documents (with icons) at the top of the Dock menu
    // through NSDocumentController, and also appends the standard Quit item.
    // Only add Clear Recent Documents to avoid duplicating both entries.
    let menu = NSMenu::new(mtm);
    menu.setTitle(&NSString::from_str("NotepadLX"));
    let target: &AnyObject = unsafe { &*this };
    let labels = crate::menu::current_labels(app);
    let clear_title = NSString::from_str(&labels.clear_recent_documents);
    let clear = unsafe {
        NSMenuItem::initWithTitle_action_keyEquivalent(
            NSMenuItem::alloc(mtm),
            &clear_title,
            Some(sel!(notepadlxClearRecentDocuments:)),
            &NSString::from_str(""),
        )
    };
    unsafe {
        clear.setTarget(Some(target));
    }
    menu.addItem(&clear);

    Retained::autorelease_return(menu).cast()
}

unsafe extern "C" fn clear_recent_documents_action(
    _this: *mut AnyObject,
    _cmd: Sel,
    _sender: *mut AnyObject,
) {
    if let Some(app) = APP_HANDLE.get() {
        crate::recent::clear_recent_state(app);
    }
}

unsafe extern "C" fn application_open_file(
    _this: *mut AnyObject,
    _cmd: Sel,
    _sender: *mut AnyObject,
    filename: *const NSString,
) -> bool {
    if !filename.is_null() {
        if let Some(app) = APP_HANDLE.get() {
            let path = unsafe { &*filename }.to_string();
            if !path.is_empty() {
                crate::recent::open_paths_from_native(app, vec![path]);
            }
        }
    }
    true
}

unsafe extern "C" fn application_open_files(
    _this: *mut AnyObject,
    _cmd: Sel,
    _sender: *mut AnyObject,
    filenames: *const NSArray<NSString>,
) {
    if let Some(mtm) = MainThreadMarker::new() {
        let application = NSApplication::sharedApplication(mtm);
        application.replyToOpenOrPrint(NSApplicationDelegateReply::Success);
    }
    if filenames.is_null() {
        return;
    }
    let Some(app) = APP_HANDLE.get() else {
        return;
    };
    let array = unsafe { &*filenames };
    let mut paths = Vec::new();
    for index in 0..array.count() {
        let item = array.objectAtIndex(index);
        paths.push(item.to_string());
    }
    if !paths.is_empty() {
        crate::recent::open_paths_from_native(app, paths);
    }
}

fn note_on_main(path: &str) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let url = NSURL::fileURLWithPath(&NSString::from_str(path));
    let controller = NSDocumentController::sharedDocumentController(mtm);
    controller.noteNewRecentDocumentURL(&url);
}

pub fn note_recent_document(app: &AppHandle, path: &str) {
    let owned = path.to_string();
    if MainThreadMarker::new().is_some() {
        note_on_main(&owned);
    } else {
        let _ = app.run_on_main_thread(move || note_on_main(&owned));
    }
}

fn clear_on_main() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let controller = NSDocumentController::sharedDocumentController(mtm);
    unsafe {
        controller.clearRecentDocuments(None);
    }
}

pub fn clear_recent_documents(app: &AppHandle) {
    if MainThreadMarker::new().is_some() {
        clear_on_main();
    } else {
        let _ = app.run_on_main_thread(clear_on_main);
    }
}

pub fn seed_recent_documents(paths: &[String]) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let controller = NSDocumentController::sharedDocumentController(mtm);
    for path in paths.iter().rev() {
        let url = NSURL::fileURLWithPath(&NSString::from_str(path));
        controller.noteNewRecentDocumentURL(&url);
    }
}
