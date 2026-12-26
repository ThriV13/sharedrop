//! Backend QObject exposed to QML as `Controller` (module com.sharedrop.app).
//!
//! Foundation milestone: properties + a stub `startUpload` invokable.
//! The real upload worker (background thread -> sharedrop-core run_job ->
//! queued UI updates) lands in the next iteration.

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, provider)]
        #[qproperty(QString, source_path)]
        #[qproperty(QString, remote_name)]
        #[qproperty(QString, status_text)]
        #[qproperty(QString, result_url)]
        #[qproperty(bool, running)]
        #[namespace = "sharedrop"]
        type Controller = super::ControllerRust;

        #[qinvokable]
        #[cxx_name = "startUpload"]
        fn start_upload(self: Pin<&mut Self>);
    }
}

use core::pin::Pin;
use cxx_qt_lib::QString;

#[derive(Default)]
pub struct ControllerRust {
    provider: QString,
    source_path: QString,
    remote_name: QString,
    status_text: QString,
    result_url: QString,
    running: bool,
}

impl ffi::Controller {
    /// Stub: real implementation wires the worker thread and
    /// sharedrop_core::run_job in the next milestone.
    pub fn start_upload(mut self: Pin<&mut Self>) {
        // Property setters consume the Pin, so reborrow for all but the last.
        self.as_mut()
            .set_status_text(QString::from("Upload requested (GUI foundation stub)"));
        self.set_running(true);
    }
}
