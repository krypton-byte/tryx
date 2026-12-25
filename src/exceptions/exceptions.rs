use pyo3::create_exception;
use pyo3::exceptions::{PyException, PyRuntimeError};
use pyo3::PyErr;
use whatsapp_rust::ErrorChainExt;

create_exception!(tryx, FailedBuildClient, PyException);
create_exception!(tryx, FailedToDecodeProto, PyException);
create_exception!(tryx, UnsupportedEventType, PyException);
create_exception!(tryx, UnsupportedBackend, PyException);
create_exception!(tryx, EventDispatchError, PyException);
create_exception!(tryx, PyPayloadBuildError, PyException);

create_exception!(tryx, ServerRejectionError, PyRuntimeError);
create_exception!(tryx, TransportUnavailableError, PyRuntimeError);
create_exception!(tryx, HttpStatusError, PyRuntimeError);

/// Map a `whatsapp-rust` typed error into the most specific Python exception
/// using zero-allocation `ErrorChainExt` inspection.
pub fn map_wa_error<E: std::error::Error + 'static>(err: E) -> PyErr {
    if let Some(rejection) = err.server_rejection() {
        let mut msg = format!("server rejected request ({}): {}", rejection.code, rejection.text);
        if let Some(backoff) = rejection.backoff {
            msg.push_str(&format!(" [backoff={backoff}s]"));
        }
        return PyErr::new::<ServerRejectionError, _>(msg);
    }
    if err.is_transport_unavailable() {
        return PyErr::new::<TransportUnavailableError, _>(err.to_string());
    }
    if let Some(status) = err.http_status() {
        return PyErr::new::<HttpStatusError, _>(format!("HTTP {status}: {err}"));
    }
    PyErr::new::<PyRuntimeError, _>(err.to_string())
}
