use std::sync::Arc;

use pyo3::prelude::*;
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;

use crate::types::JID;
use crate::voip::bridge_from_python;
use whatsapp_rust::types::call::IncomingCall;
use whatsapp_rust::wacore::types::group_call::CallLinkMedia;

#[pyclass]
pub struct VoipClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pyclass]
pub struct CallHandle {
    inner: Arc<whatsapp_rust::voip::CallHandle>,
    bridge_tasks: Arc<std::sync::Mutex<Vec<tokio::task::JoinHandle<()>>>>,
}

#[pyclass]
pub struct IncomingCallEvent {
    pub(crate) client: Arc<Client>,
    pub(crate) incoming: std::sync::Mutex<Option<IncomingCall>>,
}

#[pymethods]
impl IncomingCallEvent {
    #[getter]
    fn call_id(&self) -> PyResult<String> {
        let incoming = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?;
        incoming.as_ref().map(|v| v.action.call_id().to_string()).ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))
    }

    #[getter]
    fn peer(&self, py: Python<'_>) -> PyResult<Py<JID>> {
        let incoming = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?;
        let value = incoming.as_ref().ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))?;
        Py::new(py, JID::from(value.from.clone()))
    }

    #[getter]
    fn is_video(&self) -> PyResult<bool> {
        let incoming = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?;
        let value = incoming.as_ref().ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))?;
        Ok(matches!(value.action, whatsapp_rust::types::call::CallAction::Offer { is_video: true, .. }))
    }

    #[getter]
    fn is_voice_chat_announcement(&self) -> PyResult<bool> {
        let guard = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?;
        guard.as_ref().map(|c| c.is_voice_chat_announcement()).ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))
    }

    fn reject<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let incoming = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?.take().ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))?;
        let client = self.client.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client.voip().reject(&incoming).await.map_err(crate::exceptions::map_wa_error)
        })
    }

    fn accept<'py>(&self, py: Python<'py>, audio_source: Py<PyAny>, audio_sink: Py<PyAny>) -> PyResult<Bound<'py, PyAny>> {
        let incoming = self.incoming.lock().map_err(|_| pyo3::exceptions::PyRuntimeError::new_err("incoming call lock poisoned"))?.take().ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("incoming call already consumed"))?;
        let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), None, None)?;
        let source = bridge.audio_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing"))?;
        let sink = bridge.audio_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing"))?;
        let tasks = bridge.tasks;
        let client = self.client.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let result = client.voip().accept(&incoming).audio(source, sink).start().await;
            let handle = match result {
                Ok(handle) => handle,
                Err(error) => { for task in tasks { task.abort(); } return Err(pyo3::exceptions::PyRuntimeError::new_err(error.to_string())); }
            };
            Python::attach(|py| Py::new(py, CallHandle { inner: Arc::new(handle), bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)) }))
        })
    }
}

impl Drop for CallHandle {
    fn drop(&mut self) {
        if let Ok(mut tasks) = self.bridge_tasks.lock() {
            for task in tasks.drain(..) {
                task.abort();
            }
        }
    }
}

#[pymethods]
impl CallHandle {
    #[getter]
    fn call_id(&self) -> &str {
        self.inner.call_id()
    }

    #[getter]
    fn peer(&self, py: Python<'_>) -> PyResult<Py<JID>> {
        Py::new(py, JID::from(self.inner.peer_jid()))
    }

    fn is_muted(&self) -> bool {
        self.inner.is_muted()
    }

    fn set_muted<'py>(&self, py: Python<'py>, muted: bool) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let _ = call.set_muted(muted).await;
            Ok(())
        })
    }

    #[getter]
    fn phase(&self) -> Option<&'static str> {
        use whatsapp_rust::wacore::voip_control::CallPhase;
        self.inner.phase().map(|p| match p {
            CallPhase::Idle => "idle",
            CallPhase::Calling => "calling",
            CallPhase::Ringing => "ringing",
            CallPhase::WaitingRoom => "waiting_room",
            CallPhase::Connecting => "connecting",
            CallPhase::Active => "active",
            CallPhase::Ended => "ended",
            _ => "unknown",
        })
    }

    #[getter]
    fn media_connected(&self) -> bool {
        self.inner.media_connected()
    }

    #[getter]
    fn is_answered(&self) -> bool {
        use whatsapp_rust::wacore::voip_control::CallPhase;
        matches!(self.inner.phase(), Some(CallPhase::Connecting | CallPhase::Active))
    }

    fn hangup<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            let _ = call.terminate().await;
            Ok(())
        })
    }

    fn hangup_local<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.hangup_local().await;
            Ok(())
        })
    }

    fn wait_ended<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.wait_ended().await;
            Ok(())
        })
    }

    fn start_video<'py>(&self, py: Python<'py>, video_source: Py<PyAny>, video_sink: Py<PyAny>) -> PyResult<Bound<'py, PyAny>> {
        let bridge = crate::voip::bridge_from_python(py, None, None, Some(video_source), Some(video_sink))?;
        let source = bridge.video_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video source adapter is missing"))?;
        let sink = bridge.video_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video sink adapter is missing"))?;
        let tasks = bridge.tasks;
        let bridge_tasks = Arc::clone(&self.bridge_tasks);
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            if let Err(e) = call.start_video(source, sink).await {
                for task in tasks {
                    task.abort();
                }
                return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string()));
            }
            if let Ok(mut guard) = bridge_tasks.lock() {
                guard.extend(tasks);
            }
            Ok(())
        })
    }

    fn stop_video<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.stop_video().await.map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn resume_video<'py>(&self, py: Python<'py>, video_source: Py<PyAny>, video_sink: Py<PyAny>) -> PyResult<Bound<'py, PyAny>> {
        let bridge = crate::voip::bridge_from_python(py, None, None, Some(video_source), Some(video_sink))?;
        let source = bridge.video_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video source adapter is missing"))?;
        let sink = bridge.video_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video sink adapter is missing"))?;
        let tasks = bridge.tasks;
        let bridge_tasks = Arc::clone(&self.bridge_tasks);
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            if let Err(e) = call.resume_video(source, sink).await {
                for task in tasks {
                    task.abort();
                }
                return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string()));
            }
            if let Ok(mut guard) = bridge_tasks.lock() {
                guard.extend(tasks);
            }
            Ok(())
        })
    }

    fn re_request_video_upgrade<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.re_request_video_upgrade().await.map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn announce_video_enabled<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.announce_video_enabled().await.map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn set_video_orientation<'py>(&self, py: Python<'py>, orientation: u8) -> PyResult<Bound<'py, PyAny>> {
        let validated = wacore::voip_control::VideoOrientation::from_signaling(orientation)
            .ok_or_else(|| pyo3::exceptions::PyValueError::new_err("orientation must be 0, 1, 2, or 3"))?;
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            call.set_video_orientation_value(validated)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn media_stats(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        let stats = self.inner.media_stats();
        let dict = pyo3::types::PyDict::new(py);
        dict.set_item("rtp_received", stats.rtp_received)?;
        dict.set_item("rtp_payload_type_unexpected", stats.rtp_payload_type_unexpected)?;
        dict.set_item("srtp_unprotect_failed", stats.srtp_unprotect_failed)?;
        dict.set_item("sframe_decrypt_failed", stats.sframe_decrypt_failed)?;
        dict.set_item("audio_frames_decoded", stats.audio_frames_decoded)?;
        dict.set_item("audio_frames_delivered", stats.audio_frames_delivered)?;
        dict.set_item("audio_frames_concealed", stats.audio_frames_concealed)?;
        dict.set_item("audio_sink_dropped", stats.audio_sink_dropped)?;
        dict.set_item("video_sink_dropped", stats.video_sink_dropped)?;
        dict.set_item("peer_keyframe_requests", stats.peer_keyframe_requests)?;
        Ok(dict.into_any().unbind())
    }

    fn invite_participant<'py>(&self, py: Python<'py>, target: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let target = target.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.invite_participant(&target).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn wave_participant<'py>(&self, py: Python<'py>, target: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let target = target.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.wave_participant(&target).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn wave_all<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.wave_all().await.map_err(crate::exceptions::map_wa_error) })
    }

    fn set_hand_raised<'py>(&self, py: Python<'py>, raised: bool) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.set_hand_raised(raised).await.map_err(crate::exceptions::map_wa_error) })
    }

    /// Send an in-call emoji reaction; an empty string clears the previous one.
    fn send_reaction(&self, emoji: String) -> PyResult<()> {
        self.inner.send_reaction(emoji).map_err(crate::exceptions::map_wa_error)
    }

    fn ring_participant<'py>(&self, py: Python<'py>, target: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let target = target.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.ring_participant(&target).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn start_screen_share<'py>(&self, py: Python<'py>, screen_share_id: Option<u32>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.start_screen_share(screen_share_id).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn stop_screen_share<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.stop_screen_share().await.map_err(crate::exceptions::map_wa_error) })
    }

    fn set_approval_required<'py>(&self, py: Python<'py>, enabled: bool) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.set_approval_required(enabled).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn admit_waiting_user<'py>(&self, py: Python<'py>, target: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone(); let target = target.bind(py).borrow().as_whatsapp_jid(); let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.admit_waiting_user(&target).await.map_err(crate::exceptions::map_wa_error) })
    }

    fn deny_waiting_user<'py>(&self, py: Python<'py>, target: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let call = self.inner.clone(); let target = target.bind(py).borrow().as_whatsapp_jid(); let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move { call.deny_waiting_user(&target).await.map_err(crate::exceptions::map_wa_error) })
    }
}

#[pymethods]
impl VoipClient {
    /// Start an outgoing 1:1 PCM audio call. `audio_source` must expose
    /// `frames() -> async iterator[bytes]`; `audio_sink` must expose
    /// `write(bytes) -> awaitable`. Each audio frame is 960 little-endian
    /// signed-16-bit mono samples at 16 kHz.
    #[pyo3(signature = (peer, audio_source, audio_sink, offer_timeout_secs=None))]
    fn call<'py>(
        &self,
        py: Python<'py>,
        peer: Py<JID>,
        audio_source: Py<PyAny>,
        audio_sink: Py<PyAny>,
        offer_timeout_secs: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if let Some(secs) = offer_timeout_secs {
            if !secs.is_finite() || secs <= 0.0 {
                return Err(pyo3::exceptions::PyValueError::new_err("offer_timeout_secs must be positive"));
            }
        }
        let client = crate::clients::require_client(&self.client_rx)?;
        let peer_value = peer.bind(py).borrow().as_whatsapp_jid();
        let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), None, None)?;
        let source = bridge.audio_source.ok_or_else(|| {
            pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing")
        })?;
        let sink = bridge.audio_sink.ok_or_else(|| {
            pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing")
        })?;
        let mut tasks = bridge.tasks;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let voip = client.voip();
            let fut = voip
                .call(&peer_value)
                .audio(source, sink)
                .start();
            let result = match offer_timeout_secs {
                Some(secs) => match tokio::time::timeout(std::time::Duration::from_secs_f64(secs), fut).await {
                    Ok(res) => res.map_err(|e| e.to_string()),
                    Err(_) => Err("call offer timed out".to_string()),
                },
                None => fut.await.map_err(|e| e.to_string()),
            };
            let handle = match result {
                Ok(handle) => handle,
                Err(error) => {
                    for task in tasks.drain(..) {
                        task.abort();
                    }
                    return Err(pyo3::exceptions::PyRuntimeError::new_err(error));
                }
            };
            Python::attach(|py| {
                Py::new(
                    py,
                    CallHandle {
                        inner: Arc::new(handle),
                        bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)),
                    },
                )
            })
        })
    }

    /// Start an outgoing 1:1 call with Rust-side H.264 video source/sink.
    #[pyo3(signature = (peer, audio_source, audio_sink, video_source, video_sink, offer_timeout_secs=None))]
    fn video_call<'py>(
        &self, py: Python<'py>, peer: Py<JID>, audio_source: Py<PyAny>,
        audio_sink: Py<PyAny>, video_source: Py<PyAny>, video_sink: Py<PyAny>,
        offer_timeout_secs: Option<f64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        if let Some(secs) = offer_timeout_secs {
            if !secs.is_finite() || secs <= 0.0 {
                return Err(pyo3::exceptions::PyValueError::new_err("offer_timeout_secs must be positive"));
            }
        }
        let client = crate::clients::require_client(&self.client_rx)?;
        let peer_value = peer.bind(py).borrow().as_whatsapp_jid();
        let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), Some(video_source), Some(video_sink))?;
        let source = bridge.audio_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing"))?;
        let sink = bridge.audio_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing"))?;
        let video_source = bridge.video_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video source adapter is missing"))?;
        let video_sink = bridge.video_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("video sink adapter is missing"))?;
        let mut tasks = bridge.tasks;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let voip = client.voip();
            let fut = voip.call(&peer_value).audio(source, sink).video(video_source, video_sink).start();
            let result = match offer_timeout_secs {
                Some(secs) => match tokio::time::timeout(std::time::Duration::from_secs_f64(secs), fut).await {
                    Ok(res) => res.map_err(|e| e.to_string()),
                    Err(_) => Err("video call offer timed out".to_string()),
                },
                None => fut.await.map_err(|e| e.to_string()),
            };
            let handle = match result {
                Ok(handle) => handle,
                Err(error) => { for task in tasks.drain(..) { task.abort(); } return Err(pyo3::exceptions::PyRuntimeError::new_err(error)); }
            };
            Python::attach(|py| Py::new(py, CallHandle { inner: Arc::new(handle), bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)) }))
        })
    }

    fn group_call<'py>(&self, py: Python<'py>, peers: Vec<Py<JID>>, audio_source: Py<PyAny>, audio_sink: Py<PyAny>, video_source: Option<Py<PyAny>>, video_sink: Option<Py<PyAny>>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let targets: Vec<_> = peers.iter().map(|p| p.bind(py).borrow().as_whatsapp_jid()).collect();
        let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), video_source, video_sink)?;
        let source = bridge.audio_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing"))?;
        let sink = bridge.audio_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing"))?;
        let video = bridge.video_source.zip(bridge.video_sink); let mut tasks = bridge.tasks; let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let voip = client.voip();
            let mut builder = voip.group_call(&targets).audio(source, sink);
            if let Some((vs, vk)) = video { builder = builder.video(vs, vk); }
            let result = builder.start().await;
            let handle = match result { Ok(v) => v, Err(e) => { for task in tasks.drain(..) { task.abort(); } return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())); } };
            Python::attach(|py| Py::new(py, CallHandle { inner: Arc::new(handle), bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)) }))
        })
    }

    /// Start a lightweight audio-only voice chat in `group`.
    /// `targets=None` addresses the whole group.
    #[pyo3(signature = (group, audio_source, audio_sink, targets=None))]
    fn voice_chat<'py>(&self, py: Python<'py>, group: Py<JID>, audio_source: Py<PyAny>, audio_sink: Py<PyAny>, targets: Option<Vec<Py<JID>>>) -> PyResult<Bound<'py, PyAny>> {
        let group = group.bind(py).borrow().as_whatsapp_jid();
        let targets: Option<Vec<_>> = targets.map(|t| t.iter().map(|p| p.bind(py).borrow().as_whatsapp_jid()).collect());
        self.start_direct(py, audio_source, audio_sink, move |host, audio| async move {
            whatsapp_rust::voip::direct::voice_chat(host, &group, targets.as_deref(), audio).await
        })
    }

    /// Join an ongoing voice chat without a ringing invite.
    #[pyo3(signature = (call_id, call_creator, audio_source, audio_sink, group=None))]
    fn join_voice_chat<'py>(&self, py: Python<'py>, call_id: String, call_creator: Py<JID>, audio_source: Py<PyAny>, audio_sink: Py<PyAny>, group: Option<Py<JID>>) -> PyResult<Bound<'py, PyAny>> {
        let creator = call_creator.bind(py).borrow().as_whatsapp_jid();
        let group = group.map(|g| g.bind(py).borrow().as_whatsapp_jid());
        self.start_direct(py, audio_source, audio_sink, move |host, audio| async move {
            whatsapp_rust::voip::direct::join_voice_chat(host, &call_id, &creator, group.as_ref(), audio).await
        })
    }

    fn join_call_link<'py>(&self, py: Python<'py>, token_or_url: String, media: String, audio_source: Py<PyAny>, audio_sink: Py<PyAny>, video_source: Option<Py<PyAny>>, video_sink: Option<Py<PyAny>>) -> PyResult<Bound<'py, PyAny>> {
        let media = match media.as_str() { "audio" => CallLinkMedia::Audio, "video" => CallLinkMedia::Video, _ => return Err(pyo3::exceptions::PyValueError::new_err("media must be audio or video")) };
        let client = crate::clients::require_client(&self.client_rx)?; let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), video_source, video_sink)?;
        let source = bridge.audio_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing"))?; let sink = bridge.audio_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing"))?; let video = bridge.video_source.zip(bridge.video_sink); let mut tasks = bridge.tasks; let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let voip = client.voip();
            let mut builder = voip.call_link(&token_or_url, media).audio(source, sink); if let Some((vs, vk)) = video { builder = builder.video(vs, vk); } let result = builder.start().await;
            let handle = match result { Ok(v) => v, Err(e) => { for task in tasks.drain(..) { task.abort(); } return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())); } }; Python::attach(|py| Py::new(py, CallHandle { inner: Arc::new(handle), bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)) }))
        })
    }
}

impl VoipClient {
    /// Shared runner for `voip::direct` entry points taking PCM audio.
    fn start_direct<'py, F, Fut>(&self, py: Python<'py>, audio_source: Py<PyAny>, audio_sink: Py<PyAny>, start: F) -> PyResult<Bound<'py, PyAny>>
    where
        F: FnOnce(Arc<dyn whatsapp_rust::voip::direct::DirectCallHost>, whatsapp_rust::voip::direct::DirectAudio) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<whatsapp_rust::voip::CallHandle, whatsapp_rust::CallError>> + Send + 'static,
    {
        let client = crate::clients::require_client(&self.client_rx)?;
        let bridge = bridge_from_python(py, Some(audio_source), Some(audio_sink), None, None)?;
        let source = bridge.audio_source.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio source adapter is missing"))?;
        let sink = bridge.audio_sink.ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("audio sink adapter is missing"))?;
        let mut tasks = bridge.tasks;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<CallHandle>>(py, locals, async move {
            let audio = whatsapp_rust::voip::direct::DirectAudio::Pcm { source: Arc::new(source), sink: Arc::new(sink) };
            let handle = match start(client, audio).await {
                Ok(v) => v,
                Err(e) => { for task in tasks.drain(..) { task.abort(); } return Err(pyo3::exceptions::PyRuntimeError::new_err(e.to_string())); }
            };
            Python::attach(|py| Py::new(py, CallHandle { inner: Arc::new(handle), bridge_tasks: Arc::new(std::sync::Mutex::new(tasks)) }))
        })
    }
}
