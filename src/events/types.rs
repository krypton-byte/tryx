use std::sync::Arc;
use std::sync::OnceLock;

use waproto::protobuf::Message as ProstMessage;
use pyo3::{Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3::types::{PyDateTime};
use wacore::types::events::QrScannedWithoutMultidevice;
use whatsapp_rust::{Jid, types::events::{ConnectFailureReason, LoggedOut as WhatsAppLoggedOut }};
use whatsapp_rust::types::message::{MessageInfo as WhatsappMessageInfo};
use crate::types::{JID, MessageInfo, MessageSource, timestamp_to_py_datetime};
use crate::events::proto_cache::{
    parse_message_proto,
    parse_proto_bytes as from_string_to_python_proto,
    proto_contact_action as get_proto_contact_action_proto_type,
    proto_delete_chat_action as get_proto_delete_chat_action_proto_type,
    proto_delete_message_for_me_action as get_proto_delete_message_for_me_action_proto_type,
    proto_history_sync as get_proto_history_sync_proto_type,
    proto_lazy_conversation as get_lazy_conversation_proto_type,
    proto_mark_chat_as_read_action as get_proto_mark_chat_as_read_action_proto_type,
    proto_mute_action as get_proto_mute_action_proto_type,
    proto_sync_action_value as get_proto_sync_action_value_from_string,
};
use crate::wacore::node::Node;
use crate::wacore::stanza::{BusinessSubscription, KeyIndexInfo};

#[pyclass]
pub struct EvConnected;

#[pyclass]
pub struct EvDisconnected;

#[pyclass]
pub struct EvLoggedOut{
    #[pyo3(get)]
    on_connect: bool,
    #[pyo3(get)]
    reason: String,
}
impl EvLoggedOut {
    pub fn new(logout: WhatsAppLoggedOut) -> Self {
        Self { on_connect: logout.on_connect, reason: connect_failure_reason_to_string(&logout.reason) }
    }
}

#[pyclass(frozen)]
pub struct PairSuccessData {
    #[pyo3(get)]
    id: Py<JID>,
    #[pyo3(get)]
    lid: Py<JID>,
    #[pyo3(get)]
    business_name: String,
    #[pyo3(get)]
    platform: String,
}
#[pyclass(frozen)]
pub struct EvPairSuccess {
    inner: wacore::types::events::PairSuccess,
    data_cached: OnceLock<Py<PairSuccessData>>,
}
impl EvPairSuccess {
    pub fn new(inner: wacore::types::events::PairSuccess) -> Self {
        Self {
            inner,
            data_cached: OnceLock::new(),
        }
    }
}
#[pymethods]
impl EvPairSuccess {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<PairSuccessData>> {
        if let Some(data) = self.data_cached.get() {
            return Ok(data.clone_ref(py));
        }
        let new_data = PairSuccessData {
            id: Py::new(py, JID::from(self.inner.id.clone()))?,
            lid: Py::new(py, JID::from(self.inner.lid.clone()))?,
            business_name: self.inner.business_name.clone(),
            platform: self.inner.platform.clone(),
        };
        let py_data = Py::new(py, new_data)?;
        let _ = self.data_cached.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}
impl From<wacore::types::events::PairSuccess> for EvPairSuccess {
    fn from(event: wacore::types::events::PairSuccess) -> Self {
        EvPairSuccess::new(event)
    }
}
#[pyclass]
pub struct EvPairError {
    #[pyo3(get)]
    id: Py<JID>,
    #[pyo3(get)]
    lid: Py<JID>,
    #[pyo3(get)]
    business_name: String,
    #[pyo3(get)]
    platform: String,
    #[pyo3(get)]
    error: String,
}
impl EvPairError {
    pub fn new(py: Python<'_>, id: JID, lid: JID, business_name: String, platform: String, error: String) -> PyResult<Self> {
        Ok(Self { id: Py::new(py, id)?, lid: Py::new(py, lid)?, business_name, platform, error })
    }
}
#[pyclass]
pub struct EvPairingQrCode {
    #[pyo3(get)]
    code: String,
    #[pyo3(get)]
    timeout: u64,
}
impl EvPairingQrCode {
    pub fn new(code: String, timeout: u64) -> Self {
        Self { code, timeout }
    }

}

#[pyclass]
pub struct EvPairingCode {
    #[pyo3(get)]
    code: String,
    #[pyo3(get)]
    timeout: u64,
}

impl EvPairingCode {
    pub fn new(code: String, timeout: u64) -> Self {
        Self { code, timeout }
    }
}

#[pyclass]
pub struct EvQrScannedWithoutMultidevice;

impl From<QrScannedWithoutMultidevice> for EvQrScannedWithoutMultidevice {
    fn from(_: QrScannedWithoutMultidevice) -> Self {
        EvQrScannedWithoutMultidevice{}
    }
}


#[pyclass]
pub struct EvClientOutDated;

#[pyclass(frozen)]
pub enum ReceiptType {
    Delivered,
    Sender,
    Retry,
    Read,
    ReadSelf,
    Played,
    PlayedSelf,
    ServerError,
    Inactive,
    PeerMsg,
    HistorySync,
    EncRekeyRetry,
    Other
}

#[pyclass(frozen)]
pub struct EvReceipt {
    inner: wacore::types::events::Receipt,
    source_cache: OnceLock<Py<MessageSource>>,
    message_ids_cache: OnceLock<Py<pyo3::types::PyList>>,
    timestamp_cache: OnceLock<Py<PyDateTime>>,
    receipt_type_cache: OnceLock<Py<ReceiptType>>,
}

impl EvReceipt {
    #[inline]
    pub fn new(inner: wacore::types::events::Receipt) -> Self {
        Self {
            inner,
            source_cache: OnceLock::new(),
            message_ids_cache: OnceLock::new(),
            timestamp_cache: OnceLock::new(),
            receipt_type_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::Receipt> for EvReceipt {
    #[inline]
    fn from(event: wacore::types::events::Receipt) -> Self {
        Self::new(event)
    }
}

#[pymethods]
impl EvReceipt {
    #[getter]
    fn source(&self, py: Python<'_>) -> PyResult<Option<pyo3::Py<MessageSource>>> {
        if let Some(src) = self.source_cache.get() {
            return Ok(Some(src.clone_ref(py)));
        }
        let src = MessageSource::from(self.inner.source.clone());
        let py_src = Py::new(py, src)?;
        let _ = self.source_cache.set(py_src.clone_ref(py));
        Ok(Some(py_src))
    }

    #[getter]
    fn message_ids(&self, py: Python<'_>) -> PyResult<Py<pyo3::types::PyList>> {
        if let Some(ids) = self.message_ids_cache.get() {
            return Ok(ids.clone_ref(py));
        }
        let list = pyo3::types::PyList::new(py, self.inner.message_ids.iter().map(|id| id.as_str()))?
            .unbind();
        let _ = self.message_ids_cache.set(list.clone_ref(py));
        Ok(list)
    }

    #[getter]
    fn timestamp(&self, py: Python<'_>) -> PyResult<Py<PyDateTime>> {
        if let Some(ts) = self.timestamp_cache.get() {
            return Ok(ts.clone_ref(py));
        }
        let ts = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let _ = self.timestamp_cache.set(ts.clone_ref(py));
        Ok(ts)
    }

    #[getter]
    fn receipt_type(&self, py: Python<'_>) -> PyResult<Py<ReceiptType>> {
        if let Some(rt) = self.receipt_type_cache.get() {
            return Ok(rt.clone_ref(py));
        }
        let receipt_type = match &self.inner.r#type {
            wacore::types::presence::ReceiptType::Delivered => ReceiptType::Delivered,
            wacore::types::presence::ReceiptType::Sender => ReceiptType::Sender,
            wacore::types::presence::ReceiptType::Retry => ReceiptType::Retry,
            wacore::types::presence::ReceiptType::Read => ReceiptType::Read,
            wacore::types::presence::ReceiptType::ReadSelf => ReceiptType::ReadSelf,
            wacore::types::presence::ReceiptType::Played => ReceiptType::Played,
            wacore::types::presence::ReceiptType::PlayedSelf => ReceiptType::PlayedSelf,
            wacore::types::presence::ReceiptType::ServerError => ReceiptType::ServerError,
            wacore::types::presence::ReceiptType::Inactive => ReceiptType::Inactive,
            wacore::types::presence::ReceiptType::PeerMsg => ReceiptType::PeerMsg,
            wacore::types::presence::ReceiptType::HistorySync => ReceiptType::HistorySync,
            wacore::types::presence::ReceiptType::EncRekeyRetry => ReceiptType::EncRekeyRetry,
            wacore::types::presence::ReceiptType::Other(_) => ReceiptType::Other,
            _ => ReceiptType::Other,
        };
        let py_rt = Py::new(py, receipt_type)?;
        let _ = self.receipt_type_cache.set(py_rt.clone_ref(py));
        Ok(py_rt)
    }
}

#[pyclass]
pub enum UnavailableType {
    Unknown,
    ViewOnce,
    Hosted,
    Bot,
}

#[pyclass]
pub enum DecryptFailMode {
    Show,
    Hide
}


#[pyclass(frozen)]
pub struct EvUndecryptableMessage {
    info_inner: wacore::types::message::MessageInfo,
    info: OnceLock<pyo3::Py<MessageInfo>>,
    #[pyo3(get)]
    is_unavailable: bool,
    #[pyo3(get)]
    unavailable_type: Py<UnavailableType>,
    #[pyo3(get)]
    decrypt_fail_mode: Py<DecryptFailMode>,
}

impl EvUndecryptableMessage {
    pub fn new(
        py: Python<'_>,
        info_inner: wacore::types::message::MessageInfo,
        is_unavailable: bool,
        unavailable_type: wacore::types::events::UnavailableType,
        decrypt_fail_mode: wacore::types::events::DecryptFailMode,
    ) -> PyResult<Self> {
        let py_unavailable_type = match unavailable_type {
            wacore::types::events::UnavailableType::Unknown => UnavailableType::Unknown,
            wacore::types::events::UnavailableType::ViewOnce => UnavailableType::ViewOnce,
            wacore::types::events::UnavailableType::Hosted => UnavailableType::Hosted,
            wacore::types::events::UnavailableType::Bot => UnavailableType::Bot,
        };
        let py_decrypt_fail_mode = match decrypt_fail_mode {
            wacore::types::events::DecryptFailMode::Show => DecryptFailMode::Show,
            wacore::types::events::DecryptFailMode::Hide => DecryptFailMode::Hide,
        };

        Ok(Self {
            info_inner,
            info: OnceLock::new(),
            is_unavailable,
            unavailable_type: Py::new(py, py_unavailable_type)?,
            decrypt_fail_mode: Py::new(py, py_decrypt_fail_mode)?,
        })
    }
}

#[pymethods]
impl EvUndecryptableMessage {
    #[getter]
    fn info(&self, py: Python<'_>) -> PyResult<Option<pyo3::Py<MessageInfo>>> {
        if let Some(info) = self.info.get() {
            return Ok(Some(info.clone_ref(py)));
        }
        let info = MessageInfo::from(self.info_inner.clone());
        let py_info = Py::new(py, info)?;
        let _ = self.info.set(py_info.clone_ref(py));
        Ok(Some(py_info))
    }
}

#[pyclass(frozen)]
pub struct EvNotification{
    inner: wacore_binary::node::Node,
    node_cache: OnceLock<Py<Node>>,
}
impl EvNotification {
    pub fn new(inner: wacore_binary::node::Node) -> Self {
        Self { inner, node_cache: OnceLock::new() }
    }
}
#[pymethods]
impl EvNotification {
    #[getter]
    fn node(&self, py: Python<'_>) -> PyResult<Py<Node>> {
        if let Some(node) = self.node_cache.get() {
            Ok(node.clone_ref(py))
        } else {
            let node = Node::from_node(py, &self.inner);
            let py_node = Py::new(py, node)?;
            self.node_cache.set(py_node.clone_ref(py)).ok();
            Ok(py_node)
        }
    }
}

#[pyclass]
pub enum ChatPresence {
    Composing,
    Paused
}

#[pymethods]
impl ChatPresence {
    fn __str__(&self) -> &str {
        match self {
            ChatPresence::Composing => "composing",
            ChatPresence::Paused => "paused",
        }
    }
    fn __repr__(&self) -> &str {
        self.__str__()
    }
}

#[pyclass]
pub enum ChatPresenceMedia {
    Text,
    Audio
}

#[pymethods]
impl ChatPresenceMedia {
    fn __str__(&self) -> &str {
        match self {
            ChatPresenceMedia::Text => "text",
            ChatPresenceMedia::Audio => "audio",
        }
    }
    fn __repr__(&self) -> &str {
        self.__str__()
    }
}

#[pyclass(frozen)]
pub struct EvChatPresence {
    source: wacore::types::message::MessageSource,
    source_cache: OnceLock<pyo3::Py<MessageSource>>,
    state: ChatPresence,
    media: ChatPresenceMedia
}

impl EvChatPresence {
    pub fn new(source: wacore::types::message::MessageSource, activity: wacore::types::presence::ChatActivity) -> Self {
        let (state, media) = match activity {
            wacore::types::presence::ChatActivity::Typing => (ChatPresence::Composing, ChatPresenceMedia::Text),
            wacore::types::presence::ChatActivity::RecordingAudio => (ChatPresence::Composing, ChatPresenceMedia::Audio),
            wacore::types::presence::ChatActivity::Idle | _ => (ChatPresence::Paused, ChatPresenceMedia::Text),
        };
        Self {
            source,
            source_cache: OnceLock::new(),
            state,
            media,
        }
    }
}

impl From<wacore::types::events::ChatPresenceUpdate> for EvChatPresence {
    fn from(event: wacore::types::events::ChatPresenceUpdate) -> Self {
        EvChatPresence::new(event.source, event.state)
    }
}

#[pymethods]
impl EvChatPresence {
    #[getter]
    fn source(&self, py: Python<'_>) -> PyResult<Py<MessageSource>> {
        if let Some(cached) = self.source_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let py_source = Py::new(py, MessageSource::from(self.source.clone()))?;
        let _ = self.source_cache.set(py_source.clone_ref(py));
        Ok(py_source)
    }

    #[getter]
    fn state(&self) -> &'static str {
        match self.state {
            ChatPresence::Composing => "composing",
            ChatPresence::Paused => "paused",
        }
    }

    #[getter]
    fn media(&self) -> &'static str {
        match self.media {
            ChatPresenceMedia::Text => "text",
            ChatPresenceMedia::Audio => "audio",
        }
    }
}

#[pyclass]
pub struct EvPresence {
    #[pyo3(get)]
    from_: Py<JID>,
    #[pyo3(get)]
    unavailable: bool,
    #[pyo3(get)]
    last_seen: Option<Py<PyDateTime>>,
}
impl EvPresence {
    pub fn new(
        py: Python<'_>,
        from: Jid,
        unavailable: bool,
        last_seen: Option<whatsapp_rust::Timestamp>,
    ) -> PyResult<Self> {
        let py_last_seen = last_seen
            .map(|dt| timestamp_to_py_datetime(py, dt))
            .transpose()?;
        Ok(Self {
            from_: Py::new(py, JID::from(from))?,
            unavailable,
            last_seen: py_last_seen,
        })
    }

    pub fn from_event(py: Python<'_>, event: &wacore::types::events::PresenceUpdate) -> PyResult<Self> {
        let unavailable = matches!(event.status, wacore::types::presence::PresenceStatus::Unavailable);
        EvPresence::new(py, event.from.clone(), unavailable, event.last_seen)
    }
}

#[pyclass(frozen)]
pub struct PictureUpdateData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    author: Option<Py<JID>>,
    #[pyo3(get)]
    timestamp: Option<Py<PyDateTime>>,
    #[pyo3(get)]
    removed: bool,
    #[pyo3(get)]
    picture_id: Option<String>,
}
#[pyclass(frozen)]
pub struct EvPictureUpdate{
    inner: wacore::types::events::PictureUpdate,
    data_cached: OnceLock<Py<PictureUpdateData>>,
}
impl EvPictureUpdate {
    pub fn new(inner: wacore::types::events::PictureUpdate) -> Self {
        Self { inner, data_cached: OnceLock::new() }
    }

}
impl From<wacore::types::events::PictureUpdate> for EvPictureUpdate {
    fn from(event: wacore::types::events::PictureUpdate) -> Self {
        EvPictureUpdate::new(event)
    }
}
#[pymethods]
impl EvPictureUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<PictureUpdateData>> {
        if let Some(data) = self.data_cached.get() {
            return Ok(data.clone_ref(py));
        }
        let new_data = PictureUpdateData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            author: self
                .inner
                .author
                .clone()
                .map(|a| Py::new(py, JID::from(a)))
                .transpose()?,
            timestamp: Some(timestamp_to_py_datetime(py, self.inner.timestamp)?),
            removed: self.inner.removed,
            picture_id: self.inner.picture_id.clone(),
        };
        let py_data = Py::new(py, new_data)?;
        let _ = self.data_cached.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct UserAboutUpdateData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    status: String,
    #[pyo3(get)]
    timestamp: Option<Py<PyDateTime>>,
}

#[pyclass(frozen)]
pub struct EvUserAboutUpdate{
    inner: wacore::types::events::UserAboutUpdate,
    data_cached: OnceLock<Py<UserAboutUpdateData>>,
}

impl EvUserAboutUpdate {
    pub fn new(inner: wacore::types::events::UserAboutUpdate) -> Self {
        Self { inner, data_cached: OnceLock::new() }
    }
}
impl From<wacore::types::events::UserAboutUpdate> for EvUserAboutUpdate {
    fn from(event: wacore::types::events::UserAboutUpdate) -> Self {
        EvUserAboutUpdate::new(event)
    }
}
#[pymethods]
impl EvUserAboutUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<UserAboutUpdateData>> {
        if let Some(data) = self.data_cached.get() {
            return Ok(data.clone_ref(py));
        }
        let new_data = UserAboutUpdateData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            status: self.inner.status.clone(),
            timestamp: Some(timestamp_to_py_datetime(py, self.inner.timestamp)?),
        };
        let py_data = Py::new(py, new_data)?;
        let _ = self.data_cached.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct LazyConversation {
    inner: waproto::whatsapp::Conversation,
    parsed: OnceLock<Py<PyAny>>,
}
impl LazyConversation {
    pub fn new(inner: waproto::whatsapp::Conversation) -> Self {
        Self { inner, parsed: OnceLock::new() }
    }
}
#[pymethods]
impl LazyConversation {
    #[getter]
    fn conversation(&self, py: Python<'_>) -> PyResult<Option<Py<PyAny>>> {
        if let Some(parsed) = self.parsed.get() {
            return Ok(Some(parsed.clone_ref(py)));
        }
        let proto_type = get_lazy_conversation_proto_type(py)?;
        let proto_bytes = self.inner.encode_to_vec();
        let parsed_proto = from_string_to_python_proto(py, proto_type, &proto_bytes)?;
        let _ = self.parsed.set(parsed_proto.clone_ref(py));
        Ok(Some(parsed_proto))
    }
}

#[pyclass(frozen)]
pub struct EvJoinedGroup{
    inner: waproto::whatsapp::Conversation,
    conversation_cached: OnceLock<Py<LazyConversation>>,
}
impl EvJoinedGroup {
    pub fn new(inner: waproto::whatsapp::Conversation) -> Self {
        Self { inner, conversation_cached: OnceLock::new() }
    }
}
#[pymethods]
impl EvJoinedGroup {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<LazyConversation>> {
        if let Some(cached) = self.conversation_cached.get() {
            return Ok(cached.clone_ref(py));
        }
        let lazy_conversation = Py::new(py, LazyConversation::new(self.inner.clone()))?;
        let _ = self.conversation_cached.set(lazy_conversation.clone_ref(py));
        Ok(lazy_conversation)
    }
}

#[pyclass]
pub struct EvGroupInfoUpdate;


include!("types/profile_sync.rs");
include!("types/message_and_updates.rs");
include!("types/client.rs");