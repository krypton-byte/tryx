use std::hash::{Hash, Hasher};
use std::sync::Arc;

use pyo3::{
    Bound, FromPyObject, Py, PyAny, PyErr, PyRef, PyResult, Python,
    exceptions::{PyRuntimeError, PyValueError},
    pyclass, pymethods,
    types::{PyAnyMethods, PyBytes, PyDateTime, PyType},
};
use wacore::types::message::{
    BotEditType, EditAttribute, MessageInfo as WhatsAppMessageInfo,
    MessageSource as WhatsAppMessageSource, MsgBotInfo as WhatsAppMsgBotInfo,
};
use wacore_binary::JidExt;
use whatsapp_rust::Jid as WhatsAppJID;

/// Convert a `whatsapp_rust::Timestamp` directly to a Python `datetime` without intermediate `chrono` allocations.
#[inline]
pub fn timestamp_to_py_datetime(py: Python<'_>, ts: whatsapp_rust::Timestamp) -> PyResult<Py<PyDateTime>> {
    let date = PyDateTime::from_timestamp(py, ts.as_millis() as f64 / 1000.0, None)
        .map_err(|_| PyErr::new::<PyRuntimeError, _>("Failed to convert timestamp to datetime"))?;
    Ok(date.into())
}

/// Accepts either a `JID` object or a JID string (e.g. `"628123@s.whatsapp.net"` or `"628123"`).
#[derive(FromPyObject)]
pub enum PyJidArg<'py> {
    Jid(PyRef<'py, JID>),
    Str(String),
}

impl PyJidArg<'_> {
    #[inline]
    pub fn into_whatsapp_jid(self) -> PyResult<WhatsAppJID> {
        match self {
            PyJidArg::Jid(j) => Ok(j.inner.clone()),
            PyJidArg::Str(s) => parse_jid_str(&s),
        }
    }
}

#[inline]
pub fn parse_jid_str(s: &str) -> PyResult<WhatsAppJID> {
    if s.contains('@') {
        s.parse::<WhatsAppJID>()
            .map_err(|e| PyValueError::new_err(format!("Invalid JID '{s}': {e}")))
    } else {
        Ok(WhatsAppJID::pn(s))
    }
}

#[pyclass(from_py_object)]
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct JID {
    inner: WhatsAppJID,
}

impl From<WhatsAppJID> for JID {
    #[inline]
    fn from(jid: WhatsAppJID) -> Self {
        JID { inner: jid }
    }
}

impl From<JID> for WhatsAppJID {
    #[inline]
    fn from(jid: JID) -> Self {
        jid.inner
    }
}

impl From<Arc<WhatsAppJID>> for JID {
    #[inline]
    fn from(jid: Arc<WhatsAppJID>) -> Self {
        JID { inner: (*jid).clone() }
    }
}

impl JID {
    #[inline]
    pub fn as_whatsapp_jid(&self) -> WhatsAppJID {
        self.inner.clone()
    }

    #[inline]
    pub fn as_whatsapp_jid_ref(&self) -> &WhatsAppJID {
        &self.inner
    }
}

#[pymethods]
impl JID {
    #[new]
    #[pyo3(signature = (user, server=None))]
    fn new(user: String, server: Option<String>) -> PyResult<Self> {
        match server {
            Some(s) => {
                let server_enum = wacore_binary::jid::Server::try_from(s.as_str())
                    .map_err(|e| PyValueError::new_err(format!("Invalid server: {e}")))?;
                Ok(JID {
                    inner: WhatsAppJID::new(&user, server_enum),
                })
            }
            None => Ok(JID {
                inner: parse_jid_str(&user)?,
            }),
        }
    }

    #[classmethod]
    fn parse(_cls: &Bound<'_, PyType>, s: &str) -> PyResult<Self> {
        Ok(JID {
            inner: parse_jid_str(s)?,
        })
    }

    #[getter]
    fn user(&self) -> &str {
        self.inner.user.as_str()
    }

    #[getter]
    fn server(&self) -> String {
        self.inner.server.to_string()
    }

    #[getter]
    fn device(&self) -> u16 {
        self.inner.device
    }

    #[getter]
    fn agent(&self) -> u8 {
        self.inner.agent
    }

    #[getter]
    fn is_group(&self) -> bool {
        self.inner.is_group()
    }

    #[getter]
    fn is_lid(&self) -> bool {
        self.inner.is_lid()
    }

    #[getter]
    fn is_pn(&self) -> bool {
        self.inner.is_pn()
    }

    #[getter]
    fn is_newsletter(&self) -> bool {
        self.inner.is_newsletter()
    }

    #[getter]
    fn is_bot(&self) -> bool {
        self.inner.is_bot()
    }

    #[getter]
    fn is_broadcast_list(&self) -> bool {
        self.inner.is_broadcast_list()
    }

    #[getter]
    fn is_status_broadcast(&self) -> bool {
        self.inner.is_status_broadcast()
    }

    fn to_non_ad(&self) -> Self {
        JID {
            inner: self.inner.to_non_ad(),
        }
    }

    fn is_same_chat_as(&self, other: PyJidArg<'_>) -> PyResult<bool> {
        let other_jid = other.into_whatsapp_jid()?;
        Ok(self.inner.is_same_chat_as(&other_jid))
    }

    pub fn __str__(&self) -> String {
        self.inner.to_string()
    }

    pub fn __repr__(&self) -> String {
        format!("JID(user='{}', server='{}')", self.inner.user, self.inner.server)
    }

    fn __eq__(&self, other: &Bound<'_, PyAny>) -> bool {
        if let Ok(other_jid) = other.extract::<PyRef<'_, JID>>() {
            self.inner == other_jid.inner
        } else {
            false
        }
    }

    fn __hash__(&self) -> u64 {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.inner.hash(&mut hasher);
        hasher.finish()
    }
}

#[pyclass]
pub struct MessageSource {
    inner: Arc<WhatsAppMessageSource>,
}
#[pymethods]
impl MessageSource {
    #[getter]
    fn chat(&self) -> JID {
        JID { inner: self.inner.chat.clone() }
    }
    #[getter]
    fn sender(&self) -> JID {
        JID { inner: self.inner.sender.clone() }
    }
    #[getter]
    fn is_from_me(&self) -> bool {
        self.inner.is_from_me
    }
    #[getter]
    fn is_group(&self) -> bool {
        self.inner.is_group
    }
    #[getter]
    fn addressing_mode(&self) -> Option<&str> {
        match &self.inner.addressing_mode {
            Some(mode) => {
                match mode {
                    whatsapp_rust::types::message::AddressingMode::Pn => Some("pn"),
                    whatsapp_rust::types::message::AddressingMode::Lid => Some("lid"),
                }
            },
            None => None,
        }
    }
    #[getter]
    fn sender_alt(&self) -> Option<JID> {
        self.inner.sender_alt.as_ref().map(|jid| JID { inner: jid.clone() })
    }
    #[getter]
    fn recipient_alt(&self) -> Option<JID> {
        self.inner.recipient_alt.as_ref().map(|jid| JID { inner: jid.clone() })
    }
    #[getter]
    fn broadcast_list_owner(&self) -> Option<JID> {
        self.inner.broadcast_list_owner.as_ref().map(|jid| JID { inner: jid.clone() })
    }
    #[getter]
    fn recipient(&self) -> Option<JID> {
        self.inner.recipient.as_ref().map(|jid| JID { inner: jid.clone() })
    }
    fn __repr__(&self) -> String {
        format!("MessageSource(chat='{}', sender='{}')", self.inner.chat, self.inner.sender)
    }
}
impl From<WhatsAppMessageSource> for MessageSource {
    #[inline]
    fn from(source: WhatsAppMessageSource) -> Self {
        MessageSource {
            inner: Arc::new(source),
        }
    }
}



#[pyclass]
pub struct MsgBotInfo {
    inner: Arc<WhatsAppMsgBotInfo>,
    #[pyo3(get)]
    edit_target_id: Option<String>,
}
#[pymethods]
impl MsgBotInfo {
    #[getter]
    fn edit_type(&self) -> Option<&str> {
        self.inner.edit_type.as_ref().map(|edit_type| match edit_type {
            BotEditType::First => "First",
            BotEditType::Inner => "Inner",
            BotEditType::Last => "Last",
        })
    }
    #[getter]
    fn edit_sender_timestamp(&self, py: Python) -> PyResult<Option<pyo3::Py<PyDateTime>>> {
        self.inner.edit_sender_timestamp_ms.map(|x| timestamp_to_py_datetime(py, x)).transpose()
    }
    fn __repr__(&self, py: Python<'_>) -> String {
        format!("MsgBotInfo(edit_type={:?}, edit_sender_timestamp={:?})", self.edit_type(), self.edit_sender_timestamp(py).unwrap_or(None))
    }
}
#[pyclass]
pub struct MsgMetaInfo {
    #[pyo3(get)]
    target_id: Option<String>,
    #[pyo3(get)]
    target_sender: Option<pyo3::Py<JID>>,
    #[pyo3(get)]
    target_chat: Option<pyo3::Py<JID>>,
    #[pyo3(get)]
    thread_message_id: Option<String>,
    #[pyo3(get)]
    thread_message_sender_jid: Option<pyo3::Py<JID>>,
    #[pyo3(get)]
    content_type: Option<String>,
    #[pyo3(get)]
    appdata: Option<String>,
    #[pyo3(get)]
    reporting_tag: Option<Vec<u8>>,
    #[pyo3(get)]
    reporting_token: Option<Vec<u8>>,
    #[pyo3(get)]
    reporting_token_version: Option<i64>,
    #[pyo3(get)]
    reporting_validation_policy: Option<String>,
}

#[pyclass(skip_from_py_object)]
#[derive(Clone)]
pub struct MessageInfo {
    pub inner: Arc<WhatsAppMessageInfo>,
}

impl MessageInfo {
    #[inline]
    pub fn from_arc(inner: Arc<WhatsAppMessageInfo>) -> Self {
        MessageInfo { inner }
    }
}

impl From<WhatsAppMessageInfo> for MessageInfo {
    #[inline]
    fn from(info: WhatsAppMessageInfo) -> Self {
        MessageInfo {
            inner: Arc::new(info),
        }
    }
}

#[pyclass]
pub struct DeviceSentMeta {
    #[pyo3(get)]
    destination_jid: String,
    #[pyo3(get)]
    phash: String,
}

#[pymethods]
impl MessageInfo {
    #[getter]
    fn id(&self) -> &str {
        self.inner.id.as_str()
    }
    #[getter]
    fn r#type(&self) -> String {
        self.inner.r#type.as_ref().map(|t| t.to_string()).unwrap_or_default()
    }
    #[getter]
    fn push_name(&self) -> &str {
        self.inner.push_name.as_str()
    }
    #[getter]
    fn source(&self) -> MessageSource {
        MessageSource {
            inner: Arc::new(self.inner.source.clone()),
        }
    }
    #[getter]
    fn multicast(&self) -> bool {
        self.inner.multicast
    }
    #[getter]
    fn server_id(&self) -> &i32 {
        &self.inner.server_id
    }
    #[getter]
    fn timestamp(&self, py: Python) -> PyResult<pyo3::Py<PyDateTime>> {
        timestamp_to_py_datetime(py, self.inner.timestamp)
    }
    #[getter]
    fn media_type(&self) -> Option<String> {
        self.inner.media_type.as_ref().map(|m| m.to_string())
    }
    #[getter]
    fn edit(&self) -> &str {
        match self.inner.edit {
            EditAttribute::AdminEdit => "AdminEdit",
            EditAttribute::AdminRevoke => "AdminRevoke",
            EditAttribute::MessageEdit => "MessageEdit",
            EditAttribute::PinInChat => "PinInChat",
            EditAttribute::SenderRevoke => "SenderRevoke",
            EditAttribute::Empty => "Empty",
            EditAttribute::Unknown(_) => "Unknown",
        }
    }
    #[getter]
    fn bot_info(&self) -> Option<MsgBotInfo> {
        match &self.inner.bot_info {
            Some(msg) => {
                Some(MsgBotInfo {
                    inner: Arc::new((**msg).clone()),
                    edit_target_id: msg.edit_target_id.as_deref().map(String::from),
                })
            }
            None => None,
        }
    }
    #[getter]
    fn meta_info(&self, py: Python<'_>) -> MsgMetaInfo {
        if let Some(meta) = &self.inner.meta_info {
            MsgMetaInfo {
                target_id: meta.target_id.as_deref().map(String::from),
                target_sender: match meta.target_sender {
                    Some(ref jid) => Some(pyo3::Py::new(py, JID::from(jid.clone())).unwrap()),
                    None => None,
                },
                target_chat: match meta.target_chat {
                    Some(ref jid) => Some(pyo3::Py::new(py, JID::from(jid.clone())).unwrap()),
                    None => None,
                },
                thread_message_id: meta.thread_message_id.as_deref().map(String::from),
                thread_message_sender_jid: match meta.thread_message_sender_jid {
                    Some(ref jid) => Some(pyo3::Py::new(py, JID::from(jid.clone())).unwrap()),
                    None => None,
                },
                content_type: meta.content_type.as_deref().map(String::from),
                appdata: meta.appdata.as_deref().map(String::from),
                reporting_tag: meta.reporting_tag.as_deref().map(|b| b.to_vec()),
                reporting_token: meta.reporting_token.as_deref().map(|b| b.to_vec()),
                reporting_token_version: meta.reporting_token_version,
                reporting_validation_policy: meta.reporting_validation_policy.as_deref().map(String::from),
            }
        } else {
            MsgMetaInfo {
                target_id: None,
                target_sender: None,
                target_chat: None,
                thread_message_id: None,
                thread_message_sender_jid: None,
                content_type: None,
                appdata: None,
                reporting_tag: None,
                reporting_token: None,
                reporting_token_version: None,
                reporting_validation_policy: None,
            }
        }
    }
    #[getter]
    fn verified_name(&self, py: Python<'_>) -> PyResult<Option<pyo3::Py<PyAny>>> {
        match self.inner.verified_name {
            Some(ref name) => {
                let Some(buffer) = name.certificate.as_deref() else {
                    return Ok(None);
                };

                let proto_type = crate::events::proto_cache::proto_verified_name_certificate(py)?;
                let proto_instance = proto_type.bind(py).call0()?;
                proto_instance.call_method1("ParseFromString", (PyBytes::new(py, buffer),))?;
                Ok(Some(proto_instance.unbind()))
            }
            None => Ok(None),
        }
    }
    #[getter]
    fn device_sent_meta(&self) -> Option<DeviceSentMeta> {
        self.inner.device_sent_meta.as_ref().map(|meta| DeviceSentMeta {
            destination_jid: meta.destination_jid.clone(),
            phash: meta.phash.clone(),
        })
    }
    #[getter]
    fn category(&self) -> &str {
        match self.inner.category {
            wacore::types::message::MessageCategory::Empty => "",
            wacore::types::message::MessageCategory::Peer => "peer",
            wacore::types::message::MessageCategory::Other(ref s) => s.as_str(),
        }
    }
    #[getter]
    fn ephemeral_expiration(&self) -> Option<u32> {
        None
    }
    #[getter]
    fn is_offline(&self) -> bool {
        self.inner.is_offline
    }
    #[getter]
    fn unavailable_request_id(&self) -> Option<String> {
        self.inner.unavailable_request_id.clone()
    }
    #[getter]
    fn server_timestamp_us(&self) -> Option<i64> {
        self.inner.server_timestamp_us
    }
    #[getter]
    fn verified_level(&self) -> Option<String> {
        self.inner.verified_level.clone()
    }
    #[getter]
    fn verified_name_serial(&self) -> Option<i64> {
        self.inner.verified_name_serial
    }
    #[getter]
    fn peer_recipient_pn(&self, py: Python<'_>) -> Option<pyo3::Py<JID>> {
        self.inner.peer_recipient_pn.as_ref().map(|jid| pyo3::Py::new(py, JID::from(jid.clone())).unwrap())
    }
    #[getter]
    fn bcl_participants(&self, py: Python<'_>) -> Vec<pyo3::Py<JID>> {
        self.inner.bcl_participants.iter().map(|jid| pyo3::Py::new(py, JID::from(jid.clone())).unwrap()).collect()
    }
    fn __repr__(&self) -> String {
        format!("MessageInfo(id='{}', type='{}', push_name='{}')", self.id(), self.r#type(), self.push_name())
    }
}

#[pyclass(skip_from_py_object)]
#[derive(Clone)]
pub struct UploadResponse {
    pub inner: whatsapp_rust::upload::UploadResponse,
}

#[pymethods]
impl UploadResponse {
    #[getter]
    pub fn url(&self) -> String {
        self.inner.url.clone()
    }
    #[getter]
    pub fn direct_path(&self) -> String {
        self.inner.direct_path.clone()
    }
    #[getter]
    pub fn media_key(&self, py: Python<'_>) -> Py<PyBytes> {
        PyBytes::new(py, self.inner.media_key.as_bytes()).unbind()
    }
    #[getter]
    pub fn file_enc_sha256(&self, py: Python<'_>) -> Py<PyBytes> {
        PyBytes::new(py, self.inner.file_enc_sha256.as_bytes()).unbind()
    }
    #[getter]
    pub fn file_sha256(&self, py: Python<'_>) -> Py<PyBytes> {
        PyBytes::new(py, self.inner.file_sha256.as_bytes()).unbind()
    }
    #[getter]
    pub fn file_length(&self) -> u64 {
        self.inner.file_length
    }
    #[getter]
    pub fn media_key_timestamp(&self) -> i64 {
        self.inner.media_key_timestamp
    }
    #[getter]
    pub fn streaming_sidecar(&self, py: Python<'_>) -> Option<Py<PyBytes>> {
        self.inner.streaming_sidecar.as_ref().map(|b| PyBytes::new(py, b.as_slice()).unbind())
    }
}

#[pyclass]
pub struct ProfilePicture {
    #[pyo3(get)]    
    id: String,
    #[pyo3(get)]
    url: String,
    #[pyo3(get)]
    direct_path: Option<String>,
    #[pyo3(get)]
    hash: Option<String>,
}

impl ProfilePicture {
    pub fn new(id: String, url: String, direct_path: Option<String>, hash: Option<String>) -> Self {
        Self { id, url, direct_path, hash }
    }
}

impl From<wacore::iq::contacts::ProfilePicture> for ProfilePicture {
    fn from(picture: wacore::iq::contacts::ProfilePicture) -> Self {
        ProfilePicture::new(picture.id, picture.url, picture.direct_path, picture.hash)
    }
}


#[pyclass]
pub struct SendResult {
    #[pyo3(get)]
    pub message_id: String,
    #[pyo3(get)]
    pub to: Py<JID>
}

#[pyclass(frozen)]
pub struct LidPnEntry {
    #[pyo3(get)]
    pub lid: String,
    #[pyo3(get)]
    pub phone_number: String,
    #[pyo3(get)]
    pub created_at: i64,
    #[pyo3(get)]
    pub learning_source: String,
}

impl From<wacore::types::lid_pn::LidPnEntry> for LidPnEntry {
    fn from(value: wacore::types::lid_pn::LidPnEntry) -> Self {
        Self {
            lid: value.lid.to_string(),
            phone_number: value.phone_number.to_string(),
            created_at: value.created_at,
            learning_source: value.learning_source.as_str().to_string(),
        }
    }
}

#[pyclass(frozen)]
pub struct MediaReuploadResult {
    #[pyo3(get)]
    pub status: String,
    #[pyo3(get)]
    pub direct_path: Option<String>,
    #[pyo3(get)]
    pub message_secret: Option<Vec<u8>>,
}

impl From<whatsapp_rust::MediaRetryResult> for MediaReuploadResult {
    fn from(value: whatsapp_rust::MediaRetryResult) -> Self {
        match value {
            whatsapp_rust::MediaRetryResult::Success {
                direct_path,
                message_secret,
            } => Self {
                status: "success".to_string(),
                direct_path: Some(direct_path),
                message_secret,
            },
            whatsapp_rust::MediaRetryResult::GeneralError => Self {
                status: "general_error".to_string(),
                direct_path: None,
                message_secret: None,
            },
            whatsapp_rust::MediaRetryResult::NotFound => Self {
                status: "not_found".to_string(),
                direct_path: None,
                message_secret: None,
            },
            whatsapp_rust::MediaRetryResult::DecryptionError => Self {
                status: "decryption_error".to_string(),
                direct_path: None,
                message_secret: None,
            },
        }
    }
}
