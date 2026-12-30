#[pyclass]
pub struct EvStreamReplaced;

#[pyclass]
pub enum TempBanReason {
    SentToTooManyPeople,
    SentBlockedNyUser,
    CreateTooManyGroups,
    SentTooManySameMessage,
    Unknown,
}

#[pyclass(frozen)]
pub struct EvTemporaryData {
    #[pyo3(get)]
    code: Py<TempBanReason>,
    #[pyo3(get)]
    expire: Py<PyDateTime>,
}
impl EvTemporaryData {
    pub fn new(code: Py<TempBanReason>, expire: Py<PyDateTime>) -> Self {
        Self { code, expire}
    }
}

#[pyclass(frozen)]
pub struct EvTemporaryBan {
    pub inner: wacore::types::events::TemporaryBan,
    pub data_cache: OnceLock<Py<EvTemporaryData>>,
}
impl EvTemporaryBan {
    pub fn new(inner: wacore::types::events::TemporaryBan) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}
impl From<wacore::types::events::TemporaryBan> for EvTemporaryBan {
    fn from(event: wacore::types::events::TemporaryBan) -> Self {
        EvTemporaryBan::new(event)
    }
}
impl From<Box<wacore::types::events::TemporaryBan>> for EvTemporaryBan {
    fn from(event: Box<wacore::types::events::TemporaryBan>) -> Self {
        EvTemporaryBan::new(*event)
    }
}
#[pymethods]
impl EvTemporaryBan {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvTemporaryData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let code = match self.inner.code {
            wacore::types::events::TempBanReason::SentToTooManyPeople => TempBanReason::SentToTooManyPeople,
            wacore::types::events::TempBanReason::BlockedByUsers => TempBanReason::SentBlockedNyUser,
            wacore::types::events::TempBanReason::CreatedTooManyGroups => TempBanReason::CreateTooManyGroups,
            wacore::types::events::TempBanReason::SentTooManySameMessage => TempBanReason::SentTooManySameMessage,
            wacore::types::events::TempBanReason::BroadcastList | wacore::types::events::TempBanReason::Unknown(_) => TempBanReason::Unknown,
        };
        let expire = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            + self.inner.expire;
        let py_expire = PyDateTime::from_timestamp(py, expire.as_secs_f64(), None)?.into();
        let data = EvTemporaryData::new(Py::new(py, code)?, py_expire);
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct DeleteMessageForMeUpdateData {
    #[pyo3(get)]
    chat_jid: Py<JID>,
    #[pyo3(get)]
    participant_jid: Option<Py<JID>>,
    #[pyo3(get)]
    message_id: String,
    #[pyo3(get)]
    from_me: bool,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    #[pyo3(get)]
    action: Py<PyAny>,
    #[pyo3(get)]
    from_full_sync: bool,
}

#[pyclass(frozen)]
pub struct EvDeleteMessageForMeUpdate {
    inner: wacore::types::events::DeleteMessageForMeUpdate,
    data_cache: OnceLock<Py<DeleteMessageForMeUpdateData>>,
}
impl EvDeleteMessageForMeUpdate {
    pub fn new(inner: wacore::types::events::DeleteMessageForMeUpdate) -> Self {
        Self { inner, data_cache: OnceLock::new() }
    }
}
impl From<wacore::types::events::DeleteMessageForMeUpdate> for EvDeleteMessageForMeUpdate {
    fn from(event: wacore::types::events::DeleteMessageForMeUpdate) -> Self {
        EvDeleteMessageForMeUpdate::new(event)
    }
}
#[pymethods]
impl EvDeleteMessageForMeUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<DeleteMessageForMeUpdateData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let action_proto = from_string_to_python_proto(
            py,
            get_proto_delete_message_for_me_action_proto_type(py)?,
            self.inner.action.as_ref().encode_to_vec().as_slice(),
        )?;
        let data = DeleteMessageForMeUpdateData {
            chat_jid: Py::new(py, JID::from(self.inner.chat_jid.clone()))?,
            participant_jid: self
                .inner
                .participant_jid
                .clone()
                .map(|j| Py::new(py, JID::from(j)))
                .transpose()?,
            message_id: self.inner.message_id.clone(),
            from_me: self.inner.from_me,
            timestamp,
            action: action_proto,
            from_full_sync: self.inner.sync_origin.is_full_sync(),
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

// impl EvTemporaryBan {
//     pub fn from_wacore(value: wacore::types::events::TemporaryBan) -> Self {
//         let code = match value.code {
//             wacore::types::events::TempBanReason::SentToTooManyPeople => {
//                 TempBanReason::SentToTooManyPeople
//             }
//             wacore::types::events::TempBanReason::BlockedByUsers => {
//                 TempBanReason::SentBlockedNyUser
//             }
//             wacore::types::events::TempBanReason::CreatedTooManyGroups => {
//                 TempBanReason::CreateTooManyGroups
//             }
//             wacore::types::events::TempBanReason::SentTooManySameMessage => {
//                 TempBanReason::SentTooManySameMessage
//             }
//             wacore::types::events::TempBanReason::BroadcastList => {
//                 TempBanReason::Unknown
//             }
//             wacore::types::events::TempBanReason::Unknown(_) => TempBanReason::Unknown,
//         };

//         Python::attach(|py| {
//             Py::new(py, EvTemporaryBan {
//                 code: Py::new(py, code).unwrap(),
//                 expires_in_seconds: value.expires_in_seconds,
//                 description: value.description,
//             })
//         })
//     }
// }


#[pyclass(frozen)]
pub struct EvConnectFailure {
    #[pyo3(get)]
    reason: String,
    #[pyo3(get)]
    message: Option<String>,
    inner: Option<wacore_binary::node::Node>,
    node: OnceLock<Py<Node>>,
}
impl EvConnectFailure {
    pub fn new(
        reason: ConnectFailureReason,
        message: Option<String>,
        raw_node: Option<wacore_binary::node::Node>,
    ) -> Self {
        Self { reason: connect_failure_reason_to_string(&reason), message, inner: raw_node, node: OnceLock::new() }
    }
}
#[pymethods]
impl EvConnectFailure {
    #[getter]
    fn node(&self, py: Python<'_>) -> PyResult<Option<Py<Node>>> {
        if let Some(node) = self.node.get() {
            return Ok(Some(node.clone_ref(py)));
        }
        if let Some(raw_node) = self.inner.as_ref() {
            let node_instance = Node::from_node(py, raw_node);
            let py_node = Py::new(py, node_instance)?;
            let _ = self.node.set(py_node.clone_ref(py));
            Ok(Some(py_node))
        } else {
            Err(pyo3::exceptions::PyAttributeError::new_err("ConnectFailure does not contain a node"))
        }
    }
}

#[pyclass(frozen)]
pub struct EvStreamError{
    #[pyo3(get)]
    code: String,
    inner: Option<wacore_binary::node::Node>,
    node: OnceLock<Py<Node>>
}
impl EvStreamError {
    pub fn new(code: String, raw: Option<wacore_binary::node::Node>) -> Self {
        Self { code, inner: raw, node: OnceLock::new() }
    }
}
#[pymethods]
impl EvStreamError {
    #[getter]
    fn node(&self, py: Python<'_>) -> PyResult<Option<Py<Node>>> {
        if let Some(node) = self.node.get() {
            return Ok(Some(node.clone_ref(py)));
        }
        if let Some(raw_node) = self.inner.as_ref() {
            let node_instance = Node::from_node(py, raw_node);
            let py_node = Py::new(py, node_instance)?;
            let _ = self.node.set(py_node.clone_ref(py));
            Ok(Some(py_node))
        } else {
            Err(pyo3::exceptions::PyAttributeError::new_err("StreamError does not contain a node"))
        }
    }
}
#[pyclass(frozen)]
pub struct MessageData {
    inner: Arc<waproto::whatsapp::Message>,
    inner_message_info: Arc<wacore::types::message::MessageInfo>,
    message_info: OnceLock<Py<MessageInfo>>,
    message_proto: OnceLock<Py<PyAny>>,
}
impl MessageData {
    pub fn new(inner: Arc<waproto::whatsapp::Message>, inner_message_info: Arc<wacore::types::message::MessageInfo>) -> Self {
        Self { inner, inner_message_info, message_info: OnceLock::new(), message_proto: OnceLock::new() }
    }
}
#[pymethods]
impl MessageData {
    #[getter]
    fn conversation(&self) -> Option<&str> {
        self.inner.conversation.as_deref()
    }
    #[getter]
    fn caption(&self) -> Option<&str> {
        self.inner.image_message.as_option().and_then(|img| img.caption.as_deref())
            .or_else(|| self.inner.video_message.as_option().and_then(|vid| vid.caption.as_deref()))
            .or_else(|| self.inner.document_message.as_option().and_then(|doc| doc.caption.as_deref()))
    }
    fn get_extended_text_message(&self) -> Option<&str> {
        if let Some(etm) = self.inner.extended_text_message.as_option() {
            etm.text.as_deref()
        } else {
            None
        }
    }
    fn get_text(&self) -> Option<&str> {
        self.inner.conversation.as_deref()
            .or_else(|| self.inner.extended_text_message.as_option().and_then(|etm| etm.text.as_deref()))
    }
    #[getter]
    fn message_info(&self, py: Python) -> PyResult<Py<MessageInfo>> {
        if let Some(info) = self.message_info.get() {
            Ok(info.clone_ref(py))
        } else {
            let info = MessageInfo::from_arc(Arc::clone(&self.inner_message_info));
            let py_info = Py::new(py, info)?;
            self.message_info.set(py_info.clone_ref(py)).ok();
            Ok(py_info)
        }
    }
    #[getter]
    fn raw_proto(&self, py: Python) -> PyResult<Py<PyAny>> {
        match self.message_proto.get() {
            Some(proto) => Ok(proto.clone_ref(py)),
            None => {
                let buffer = self.inner.as_ref().encode_to_vec();

                let new_proto = parse_message_proto(py, &buffer)?;
                let out_proto = new_proto.clone_ref(py);
                self.message_proto.set(out_proto.clone_ref(py)).ok();
                Ok(out_proto)
            },
        }
    }
    fn __repr__(&self) -> String {
        format!("Message(conversation={:?}, caption={:?})", self.conversation(), self.caption())
    }
}     


#[pyclass(frozen)]
pub struct EvMessage {
    pub inner: Arc<waproto::whatsapp::Message>,
    pub inner_message_info: Arc<wacore::types::message::MessageInfo>,
    pub data_cache: OnceLock<Py<MessageData>>,
    chat_cache: OnceLock<Py<JID>>,
    sender_cache: OnceLock<Py<JID>>,
    timestamp_cache: OnceLock<Py<PyDateTime>>,
}
impl EvMessage {
    pub fn new(inner: waproto::whatsapp::Message, message_info: WhatsappMessageInfo) -> Self {
        Self::from_arcs(Arc::new(inner), Arc::new(message_info))
    }

    #[inline]
    pub fn from_arcs(inner: Arc<waproto::whatsapp::Message>, message_info: Arc<WhatsappMessageInfo>) -> Self {
        Self {
            inner,
            inner_message_info: message_info,
            data_cache: OnceLock::new(),
            chat_cache: OnceLock::new(),
            sender_cache: OnceLock::new(),
            timestamp_cache: OnceLock::new(),
        }
    }
}
#[pymethods]
impl EvMessage {
    #[getter]
    fn data(&self, py: Python) -> PyResult<Py<MessageData>> {
        if let Some(data) = self.data_cache.get() {
            Ok(data.clone_ref(py))
        } else {
            let new_data = MessageData::new(Arc::clone(&self.inner), Arc::clone(&self.inner_message_info));
            let py_data = Py::new(py, new_data)?;
            let _ = self.data_cache.set(py_data.clone_ref(py));
            Ok(py_data)
        }
    }

    #[getter]
    fn id(&self) -> &str {
        self.inner_message_info.id.as_str()
    }

    #[getter]
    fn chat(&self, py: Python<'_>) -> PyResult<Py<JID>> {
        if let Some(cached) = self.chat_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let jid = Py::new(py, JID::from(self.inner_message_info.source.chat.clone()))?;
        let _ = self.chat_cache.set(jid.clone_ref(py));
        Ok(jid)
    }

    #[getter]
    fn sender(&self, py: Python<'_>) -> PyResult<Py<JID>> {
        if let Some(cached) = self.sender_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let jid = Py::new(py, JID::from(self.inner_message_info.source.sender.clone()))?;
        let _ = self.sender_cache.set(jid.clone_ref(py));
        Ok(jid)
    }

    #[getter]
    fn is_from_me(&self) -> bool {
        self.inner_message_info.source.is_from_me
    }

    #[getter]
    fn is_group(&self) -> bool {
        self.inner_message_info.source.is_group
    }

    #[getter]
    fn push_name(&self) -> &str {
        self.inner_message_info.push_name.as_str()
    }

    #[getter]
    fn timestamp(&self, py: Python<'_>) -> PyResult<Py<PyDateTime>> {
        if let Some(cached) = self.timestamp_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let ts = timestamp_to_py_datetime(py, self.inner_message_info.timestamp)?;
        let _ = self.timestamp_cache.set(ts.clone_ref(py));
        Ok(ts)
    }

    #[getter]
    fn text(&self) -> Option<&str> {
        self.inner.conversation.as_deref()
            .or_else(|| self.inner.extended_text_message.as_option().and_then(|etm| etm.text.as_deref()))
    }

    #[getter]
    fn caption(&self) -> Option<&str> {
        self.inner.image_message.as_option().and_then(|img| img.caption.as_deref())
            .or_else(|| self.inner.video_message.as_option().and_then(|vid| vid.caption.as_deref()))
            .or_else(|| self.inner.document_message.as_option().and_then(|doc| doc.caption.as_deref()))
    }

    #[getter]
    fn media_type(&self) -> Option<String> {
        self.inner_message_info.media_type.as_ref().map(|m| m.to_string())
    }

    #[getter]
    fn has_media(&self) -> bool {
        self.inner.image_message.is_set()
            || self.inner.video_message.is_set()
            || self.inner.document_message.is_set()
            || self.inner.audio_message.is_set()
            || self.inner.sticker_message.is_set()
    }
}

pub fn connect_failure_reason_to_string(reason: &ConnectFailureReason) -> String {
    match reason {
        ConnectFailureReason::BadUserAgent => "BadUserAgent".into(),
        ConnectFailureReason::LoggedOut => "LoggedOut".into(),
        ConnectFailureReason::CatExpired => "CatExpired".into(),
        ConnectFailureReason::CatInvalid => "CatInvalid".into(),
        ConnectFailureReason::ClientOutdated => "ClientOutdated".into(),
        ConnectFailureReason::ClientUnknown => "ClientUnknown".into(),
        ConnectFailureReason::Generic => "Generic".into(),
        ConnectFailureReason::TempBanned => "TempBanned".into(),
        ConnectFailureReason::UnknownLogout => "Unknown".into(),
        ConnectFailureReason::NotFound => "NotFound".into(),
        ConnectFailureReason::ServiceUnavailable => "ServiceUnavailable".into(),
        ConnectFailureReason::InternalServerError => "InternalServerError".into(),
        ConnectFailureReason::Experimental => "Experimental".into(),
        ConnectFailureReason::Unknown(value) => format!("Unknown({})", value).into(),
        ConnectFailureReason::AccountLocked => "AccountLocked".into(), 
    }
}

#[pyclass(frozen)]
pub struct EvArchiveUpdate {
    inner: wacore::types::events::ArchiveUpdate,
    data_cache: OnceLock<Py<EvArchiveUpdateData>>,
}

#[pyclass(frozen)]
pub struct EvArchiveUpdateData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    action: Box<waproto::whatsapp::sync_action_value::ArchiveChatAction>,
    #[pyo3(get)]
    from_full_sync: bool,
    action_cache: OnceLock<Py<PyAny>>,
}
impl EvArchiveUpdate {
    pub fn new(inner: wacore::types::events::ArchiveUpdate) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::ArchiveUpdate> for EvArchiveUpdate {
    fn from(event: wacore::types::events::ArchiveUpdate) -> Self {
        EvArchiveUpdate::new(event)
    }
}

#[pymethods]
impl EvArchiveUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvArchiveUpdateData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = EvArchiveUpdateData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            timestamp,
            action: Box::new((*self.inner.action).clone()),
            from_full_sync: self.inner.sync_origin.is_full_sync(),
            action_cache: OnceLock::new(),
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pymethods]
impl EvArchiveUpdateData {
    #[getter]
    fn action(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        if let Some(cache) = self.action_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let proto_instance = from_string_to_python_proto(
            py,
            get_proto_sync_action_value_from_string(py)?,
            self.action.as_ref().encode_to_vec().as_slice(),
        )?;
        let _ = self.action_cache.set(proto_instance.clone_ref(py));
        Ok(proto_instance)
    }
}

#[pyclass(frozen)]
pub struct EvDisappearingModeChangedData {
    #[pyo3(get)]
    from_: Py<JID>,
    #[pyo3(get)]
    duration: u32,
    #[pyo3(get)]
    setting_timestamp: u64
}

#[pyclass(frozen)]
pub struct EvDisappearingModeChanged {
    inner: wacore::types::events::DisappearingModeChanged,
    data_cache: OnceLock<Py<EvDisappearingModeChangedData>>,
}

impl EvDisappearingModeChanged {
    pub fn new(inner: wacore::types::events::DisappearingModeChanged) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::DisappearingModeChanged> for EvDisappearingModeChanged {
    fn from(event: wacore::types::events::DisappearingModeChanged) -> Self {
        EvDisappearingModeChanged::new(event)
    }
}

#[pymethods]
impl EvDisappearingModeChanged {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvDisappearingModeChangedData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let data = EvDisappearingModeChangedData {
            from_: Py::new(py, JID::from(self.inner.from.clone()))?,
            duration: self.inner.duration,
            setting_timestamp: self.inner.setting_timestamp.as_secs() as u64,
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct EvContactNumberChangedData {
    #[pyo3(get)]
    old_jid: Py<JID>,
    #[pyo3(get)]
    new_jid: Py<JID>,
    #[pyo3(get)]
    old_lid: Option<Py<JID>>,
    #[pyo3(get)]
    new_lid: Option<Py<JID>>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
}

#[pyclass(frozen)]
pub struct EvContactNumberChanged {
    inner: wacore::types::events::ContactNumberChanged,
    data_cache: OnceLock<Py<EvContactNumberChangedData>>,
}

impl EvContactNumberChanged {
    pub fn new(inner: wacore::types::events::ContactNumberChanged) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::ContactNumberChanged> for EvContactNumberChanged {
    fn from(event: wacore::types::events::ContactNumberChanged) -> Self {
        EvContactNumberChanged::new(event)
    }
}

#[pymethods]
impl EvContactNumberChanged {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvContactNumberChangedData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = EvContactNumberChangedData {
            old_jid: Py::new(py, JID::from(self.inner.old_jid.clone()))?,
            new_jid: Py::new(py, JID::from(self.inner.new_jid.clone()))?,
            old_lid: self
                .inner
                .old_lid
                .clone()
                .map(|j| Py::new(py, JID::from(j)))
                .transpose()?,
            new_lid: self
                .inner
                .new_lid
                .clone()
                .map(|j| Py::new(py, JID::from(j)))
                .transpose()?,
            timestamp,
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct EvContactSyncRequestedData {
    #[pyo3(get)]
    after: Option<Py<PyDateTime>>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
}

#[pyclass(frozen)]
pub struct EvContactSyncRequested {
    inner: wacore::types::events::ContactSyncRequested,
    data_cache: OnceLock<Py<EvContactSyncRequestedData>>,
}

impl EvContactSyncRequested {
    pub fn new(inner: wacore::types::events::ContactSyncRequested) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::ContactSyncRequested> for EvContactSyncRequested {
    fn from(event: wacore::types::events::ContactSyncRequested) -> Self {
        EvContactSyncRequested::new(event)
    }
}

#[pymethods]
impl EvContactSyncRequested {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvContactSyncRequestedData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let after = self
            .inner
            .after
            .map(|dt| timestamp_to_py_datetime(py, dt))
            .transpose()?;
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = EvContactSyncRequestedData { after, timestamp };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct EvContactUpdatedData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
}

#[pyclass(frozen)]
pub struct EvContactUpdated {
    inner: wacore::types::events::ContactUpdated,
    data_cache: OnceLock<Py<EvContactUpdatedData>>,
}

impl EvContactUpdated {
    pub fn new(inner: wacore::types::events::ContactUpdated) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::ContactUpdated> for EvContactUpdated {
    fn from(event: wacore::types::events::ContactUpdated) -> Self {
        EvContactUpdated::new(event)
    }
}

#[pymethods]
impl EvContactUpdated {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvContactUpdatedData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = EvContactUpdatedData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            timestamp,
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass(frozen)]
pub struct EvStarUpdateData {
    #[pyo3(get)]
    chat_jid: Py<JID>,
    #[pyo3(get)]
    participant_jid: Option<Py<JID>>,
    #[pyo3(get)]
    message_id: String,
    #[pyo3(get)]
    from_me: bool,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    #[pyo3(get)]
    from_full_sync: bool,
    #[pyo3(get)]
    starred: Option<bool>,
}

#[pyclass(frozen)]
pub struct EvStarUpdate {
    inner: wacore::types::events::StarUpdate,
    data_cache: OnceLock<Py<EvStarUpdateData>>,
}

impl EvStarUpdate {
    pub fn new(inner: wacore::types::events::StarUpdate) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}

impl From<wacore::types::events::StarUpdate> for EvStarUpdate {
    fn from(event: wacore::types::events::StarUpdate) -> Self {
        EvStarUpdate::new(event)
    }
}

#[pymethods]
impl EvStarUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<EvStarUpdateData>> {
        if let Some(cached) = self.data_cache.get() {
            return Ok(cached.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = EvStarUpdateData {
            chat_jid: Py::new(py, JID::from(self.inner.chat_jid.clone()))?,
            participant_jid: self
                .inner
                .participant_jid
                .clone()
                .map(|j| Py::new(py, JID::from(j)))
                .transpose()?,
            message_id: self.inner.message_id.clone(),
            from_me: self.inner.from_me,
            timestamp,
            from_full_sync: self.inner.sync_origin.is_full_sync(),
            starred: self.inner.action.starred,
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

#[pyclass]
pub struct GroupParticipant {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    phone_number: Option<Py<JID>>
}

#[pyclass]
pub enum GroupNotificationAction {
    Add {
        participants: Vec<Py<GroupParticipant>>,
        reason: Option<String>,
    },
    Remove {
        participants: Vec<Py<GroupParticipant>>,
        reason: Option<String>,
    },
    Promote {
        participants: Vec<Py<GroupParticipant>>,
    },
    Demote {
        participants: Vec<Py<GroupParticipant>>,
    },
    Modify {
        participants: Vec<Py<GroupParticipant>>,
    },
    Subject {
        subject: String,
        subject_owner: Option<Py<JID>>,
        subject_owner_pn: Option<Py<JID>>,
        subject_owner_username: Option<String>,
        subject_timestamp: Option<Py<PyDateTime>>,
    },
    Description {
        id: String,
        description: Option<String>,
    },
    Locked {
        threshold: Option<String>,
    },
    Unlocked(),
    Announce(),
    NotAnnounce(),
    Ephemeral {
        expiration: u32,
        trigger: Option<u32>,
    },
    MembershipApprovalMode {
        enabled: bool,
    },
    MembershipApprovalRequest {
        request_method: String,
        parent_group_jid: Option<Py<JID>>,
    },
    CreatedMembershipRequests {
        request_method: String,
        parent_group_jid: Option<Py<JID>>,
        requests: Vec<Py<GroupParticipant>>,
    },
    RevokedMembershipRequests {
        participants: Vec<Py<JID>>,
    },
    MemberAddMode {
        mode: String,
    },
    NoFrequentlyForwarded(),
    FrequentlyForwardedOk(),
    Invite{
        code: String,
    },
    RevokeInvite(),
    GrowthLocked {
        expiration: u32,
        lock_type: String,
    },
    GrowthUnlocked(),
    Create {
        raw: Py<Node>,
    },
    Delete {
        reason: Option<String>,
    },
    Link {
        link_type: String,
        raw: Py<Node>,
    },
    Unlink {
        unlink_type: String,
        unlink_reason: Option<String>,
        raw: Py<Node>,
    },
    LinkedGroupPromote {
        participants: Vec<Py<GroupParticipant>>,
    },
    LinkedGroupDemote {
        participants: Vec<Py<GroupParticipant>>,
    },
    Suspended(),
    Unsuspended(),
    AutoAddDisabled(),
    IsCapiHostedGroup(),
    GroupSafetyCheck(),
    LimitSharingEnabled {
        trigger: Option<u32>,
    },
    AllowAdminReports(),
    NotAllowAdminReports(),
    Reports(),
    AllowNonAdminSubGroupCreation(),
    NotAllowNonAdminSubGroupCreation(),
    CreatedSubGroupSuggestion {
        raw: Py<Node>,
    },
    RevokedSubGroupSuggestions {
        raw: Py<Node>,
    },
    ChangeNumber {
        new_owner: Option<Py<JID>>,
        sub_group_suggestions: Vec<Py<JID>>,
    },
    Unknown {
        tag: String,
    }

}

#[pyclass]
pub struct GroupUpdateData{
    #[pyo3(get)]
    group_jid: Py<JID>,
    #[pyo3(get)]
    participant: Option<Py<JID>>,
    #[pyo3(get)]
    participant_pn: Option<Py<JID>>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    #[pyo3(get)]
    is_lid_addressing_mode: bool,
    #[pyo3(get)]
    action: Py<GroupNotificationAction>
}

#[pyclass(frozen)]
pub struct EvGroupUpdate {
    inner: wacore::types::events::GroupUpdate,
    data_cache: OnceLock<Py<GroupUpdateData>>,
}
impl EvGroupUpdate {
    pub fn new(inner: wacore::types::events::GroupUpdate) -> Self {
        Self { inner, data_cache: OnceLock::new() }
    }
}
#[pymethods]
impl EvGroupUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<GroupUpdateData>> {
        if let Some(data) = self.data_cache.get() {
            return Ok(data.clone_ref(py));
        }
        let participant = self
            .inner
            .participant
            .as_ref()
            .map(|p| Py::new(py, JID::from(p.clone())))
            .transpose()?;
        let participant_pn = self
            .inner
            .participant_pn
            .as_ref()
            .map(|pn| Py::new(py, JID::from(pn.clone())))
            .transpose()?;
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;

        let py_group_participants = |participants: &[wacore::stanza::groups::GroupParticipantInfo]| -> PyResult<Vec<Py<GroupParticipant>>> {
            participants
                .iter()
                .map(|p| {
                    let group_participant = GroupParticipant {
                        jid: Py::new(py, JID::from(p.jid.clone()))?,
                        phone_number: p
                            .phone_number
                            .as_ref()
                            .map(|pn| Py::new(py, JID::from(pn.clone())))
                            .transpose()?,
                    };
                    Py::new(py, group_participant)
                })
                .collect()
        };

        let action = match &*self.inner.action {
            wacore::stanza::groups::GroupNotificationAction::Add { participants, reason, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::Add { participants: py_participants, reason: reason.clone() }
            }
            wacore::stanza::groups::GroupNotificationAction::Remove { participants, reason, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::Remove { participants: py_participants, reason: reason.clone() }
            }
            wacore::stanza::groups::GroupNotificationAction::Promote { participants, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::Promote { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::Demote { participants, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::Demote { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::Modify { participants, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::Modify { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::Subject { subject, subject_owner, subject_owner_pn, subject_owner_username, subject_time, .. } => {
                let py_subject_owner = subject_owner
                    .as_ref()
                    .map(|o| Py::new(py, JID::from(o.clone())))
                    .transpose()?;
                let py_subject_owner_pn = subject_owner_pn
                    .as_ref()
                    .map(|o| Py::new(py, JID::from(o.clone())))
                    .transpose()?;
                let py_subject_timestamp = subject_time
                    .map(|t| PyDateTime::from_timestamp(py, t as f64, None).map(Into::into))
                    .transpose()?;
                GroupNotificationAction::Subject {
                    subject: subject.clone(),
                    subject_owner: py_subject_owner,
                    subject_owner_pn: py_subject_owner_pn,
                    subject_owner_username: subject_owner_username.clone(),
                    subject_timestamp: py_subject_timestamp,
                }
            }
            wacore::stanza::groups::GroupNotificationAction::Description { id, description, .. } => {
                GroupNotificationAction::Description { id: id.clone(), description: description.clone() }
            }
            wacore::stanza::groups::GroupNotificationAction::Locked { threshold, .. } => {
                GroupNotificationAction::Locked { threshold: threshold.clone() }
            }
            wacore::stanza::groups::GroupNotificationAction::Unlocked => GroupNotificationAction::Unlocked(),
            wacore::stanza::groups::GroupNotificationAction::Announce => GroupNotificationAction::Announce(),
            wacore::stanza::groups::GroupNotificationAction::NotAnnounce => GroupNotificationAction::NotAnnounce(),
            wacore::stanza::groups::GroupNotificationAction::Ephemeral { expiration, trigger, .. } => GroupNotificationAction::Ephemeral { expiration: *expiration, trigger: *trigger },
            wacore::stanza::groups::GroupNotificationAction::MembershipApprovalMode { enabled, .. } => GroupNotificationAction::MembershipApprovalMode { enabled: *enabled },
            wacore::stanza::groups::GroupNotificationAction::MemberAddMode { mode, .. } => GroupNotificationAction::MemberAddMode { mode: mode.clone() },
            wacore::stanza::groups::GroupNotificationAction::NoFrequentlyForwarded => GroupNotificationAction::NoFrequentlyForwarded(),
            wacore::stanza::groups::GroupNotificationAction::FrequentlyForwardedOk => GroupNotificationAction::FrequentlyForwardedOk(),
            wacore::stanza::groups::GroupNotificationAction::Invite { code, .. } => GroupNotificationAction::Invite { code: code.clone() },
            wacore::stanza::groups::GroupNotificationAction::RevokeInvite => GroupNotificationAction::RevokeInvite(),
            wacore::stanza::groups::GroupNotificationAction::GrowthLocked { expiration, lock_type, .. } => GroupNotificationAction::GrowthLocked { expiration: *expiration, lock_type: lock_type.clone() },
            wacore::stanza::groups::GroupNotificationAction::GrowthUnlocked => GroupNotificationAction::GrowthUnlocked(),
            wacore::stanza::groups::GroupNotificationAction::Create { raw, .. } => {
                let py_raw = Py::new(py, Node::from_node(py, raw))?;
                GroupNotificationAction::Create { raw: py_raw }
            }
            wacore::stanza::groups::GroupNotificationAction::Delete { reason, .. } => GroupNotificationAction::Delete { reason: reason.clone() },
            wacore::stanza::groups::GroupNotificationAction::Link { link_type, raw, .. } => {
                let py_raw = Py::new(py, Node::from_node(py, raw))?;
                GroupNotificationAction::Link { link_type: link_type.clone(), raw: py_raw }
            }
            wacore::stanza::groups::GroupNotificationAction::Unlink { unlink_type, unlink_reason, raw, .. } => {
                let py_raw = Py::new(py, Node::from_node(py, raw))?;
                GroupNotificationAction::Unlink { unlink_type: unlink_type.clone(), unlink_reason: unlink_reason.clone(), raw: py_raw }
            }
            wacore::stanza::groups::GroupNotificationAction::MembershipApprovalRequest { request_method, parent_group_jid, .. } => {
                let method_str = format!("{:?}", request_method);
                let py_parent = parent_group_jid
                    .as_ref()
                    .map(|j| Py::new(py, JID::from(j.clone())))
                    .transpose()?;
                GroupNotificationAction::MembershipApprovalRequest { request_method: method_str, parent_group_jid: py_parent }
            }
            wacore::stanza::groups::GroupNotificationAction::CreatedMembershipRequests { request_method, parent_group_jid, requests, .. } => {
                let method_str = format!("{:?}", request_method);
                let py_parent = parent_group_jid
                    .as_ref()
                    .map(|j| Py::new(py, JID::from(j.clone())))
                    .transpose()?;
                let py_requests = py_group_participants(requests)?;
                GroupNotificationAction::CreatedMembershipRequests { request_method: method_str, parent_group_jid: py_parent, requests: py_requests }
            }
            wacore::stanza::groups::GroupNotificationAction::RevokedMembershipRequests { participants, .. } => {
                let py_participants = participants
                    .iter()
                    .map(|j| Py::new(py, JID::from(j.clone())))
                    .collect::<PyResult<Vec<_>>>()?;
                GroupNotificationAction::RevokedMembershipRequests { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::LinkedGroupPromote { participants, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::LinkedGroupPromote { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::LinkedGroupDemote { participants, .. } => {
                let py_participants = py_group_participants(participants)?;
                GroupNotificationAction::LinkedGroupDemote { participants: py_participants }
            }
            wacore::stanza::groups::GroupNotificationAction::Suspended => GroupNotificationAction::Suspended(),
            wacore::stanza::groups::GroupNotificationAction::Unsuspended => GroupNotificationAction::Unsuspended(),
            wacore::stanza::groups::GroupNotificationAction::AutoAddDisabled => GroupNotificationAction::AutoAddDisabled(),
            wacore::stanza::groups::GroupNotificationAction::IsCapiHostedGroup => GroupNotificationAction::IsCapiHostedGroup(),
            wacore::stanza::groups::GroupNotificationAction::GroupSafetyCheck => GroupNotificationAction::GroupSafetyCheck(),
            wacore::stanza::groups::GroupNotificationAction::LimitSharingEnabled { trigger, .. } => {
                GroupNotificationAction::LimitSharingEnabled { trigger: *trigger }
            }
            wacore::stanza::groups::GroupNotificationAction::AllowAdminReports => GroupNotificationAction::AllowAdminReports(),
            wacore::stanza::groups::GroupNotificationAction::NotAllowAdminReports => GroupNotificationAction::NotAllowAdminReports(),
            wacore::stanza::groups::GroupNotificationAction::Reports => GroupNotificationAction::Reports(),
            wacore::stanza::groups::GroupNotificationAction::AllowNonAdminSubGroupCreation => GroupNotificationAction::AllowNonAdminSubGroupCreation(),
            wacore::stanza::groups::GroupNotificationAction::NotAllowNonAdminSubGroupCreation => GroupNotificationAction::NotAllowNonAdminSubGroupCreation(),
            wacore::stanza::groups::GroupNotificationAction::CreatedSubGroupSuggestion { raw, .. } => {
                let py_raw = Py::new(py, Node::from_node(py, raw))?;
                GroupNotificationAction::CreatedSubGroupSuggestion { raw: py_raw }
            }
            wacore::stanza::groups::GroupNotificationAction::RevokedSubGroupSuggestions { raw, .. } => {
                let py_raw = Py::new(py, Node::from_node(py, raw))?;
                GroupNotificationAction::RevokedSubGroupSuggestions { raw: py_raw }
            }
            wacore::stanza::groups::GroupNotificationAction::ChangeNumber { new_owner, sub_group_suggestions, .. } => {
                let py_new_owner = new_owner
                    .as_ref()
                    .map(|j| Py::new(py, JID::from(j.clone())))
                    .transpose()?;
                let py_suggestions = sub_group_suggestions
                    .iter()
                    .map(|j| Py::new(py, JID::from(j.clone())))
                    .collect::<PyResult<Vec<_>>>()?;
                GroupNotificationAction::ChangeNumber { new_owner: py_new_owner, sub_group_suggestions: py_suggestions }
            }
            wacore::stanza::groups::GroupNotificationAction::Unknown { tag, .. } => GroupNotificationAction::Unknown { tag: tag.clone() },
            _ => GroupNotificationAction::Unknown { tag: "unknown".to_string() },
        };
        let action = Py::new(py, action)?;
        let data = GroupUpdateData {
            group_jid: Py::new(py, JID::from(self.inner.group_jid.clone()))?,
            participant,
            participant_pn,
            timestamp,
            is_lid_addressing_mode: self.inner.addressing_mode == whatsapp_rust::types::message::AddressingMode::Lid,
            action,
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}


#[pyclass(frozen)]
pub struct ContactUpdateData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    action_cache: OnceLock<Py<PyAny>>,
    action: Box<waproto::whatsapp::sync_action_value::ContactAction>,
    #[pyo3(get)]
    from_full_sync: bool,
}

#[pymethods]
impl ContactUpdateData {
    #[getter]
    fn action(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        if let Some(cache) = self.action_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let proto_instance = from_string_to_python_proto(
            py,
            get_proto_contact_action_proto_type(py)?,
            self.action.as_ref().encode_to_vec().as_slice(),
        )?;
        let _ = self.action_cache.set(proto_instance.clone_ref(py));
        Ok(proto_instance)
    }
}

#[pyclass(frozen)]
pub struct EvContactUpdate {
    inner: wacore::types::events::ContactUpdate,
    contact_cache: OnceLock<Py<ContactUpdateData>>,
}

impl EvContactUpdate {
    pub fn new(inner: wacore::types::events::ContactUpdate) -> Self {
        Self {
            inner,
            contact_cache: OnceLock::new(),
        }
    }
}
#[pymethods]
impl EvContactUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<ContactUpdateData>> {
        if let Some(cache) = self.contact_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let timestamp = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = ContactUpdateData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            timestamp,
            action: self.inner.action.clone(),
            from_full_sync: self.inner.sync_origin.is_full_sync(),
            action_cache: OnceLock::new(),
        };
        let py_data = Py::new(py, data)?;
        let _ = self.contact_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}
impl From<wacore::types::events::ContactUpdate> for EvContactUpdate {
    fn from(event: wacore::types::events::ContactUpdate) -> Self {
        EvContactUpdate::new(event)
    }
}
#[pyclass(frozen)]
pub struct NewsletterLiveUpdateReaction {
    #[pyo3(get)]
    code: String,
    #[pyo3(get)]
    count: u64,
}

#[pyclass(frozen)]
pub struct NewsletterUpdateMessage {
    #[pyo3(get)]
    server_id: u64,
    #[pyo3(get)]
    reactions: Vec<Py<NewsletterLiveUpdateReaction>>,
}

#[pyclass(frozen)]
pub struct NewsletterLiveUpdateData {
    #[pyo3(get)]
    newsletter_jid: Py<JID>,
    #[pyo3(get)]
    messages: Vec<Py<NewsletterUpdateMessage>>,
}
impl NewsletterLiveUpdateData {
    fn new(newsletter_jid: Py<JID>, messages: Vec<Py<NewsletterUpdateMessage>>) -> Self {
        Self { newsletter_jid, messages }
    }
}
#[pyclass(frozen)]
pub struct EvNewsletterLiveUpdate {
    inner: wacore::types::events::NewsletterLiveUpdate,
    data_cache: OnceLock<Py<NewsletterLiveUpdateData>>,
}
impl EvNewsletterLiveUpdate {
    pub fn new(inner: wacore::types::events::NewsletterLiveUpdate) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}
#[pymethods]
impl EvNewsletterLiveUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<NewsletterLiveUpdateData>> {
        if let Some(cache) = self.data_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let messages = self
            .inner
            .messages
            .iter()
            .map(|msg| {
                let reactions = msg
                    .reactions
                    .iter()
                    .map(|r| {
                        Py::new(
                            py,
                            NewsletterLiveUpdateReaction {
                                code: r.code.clone(),
                                count: r.count,
                            },
                        )
                    })
                    .collect::<PyResult<Vec<_>>>()?;
                Py::new(
                    py,
                    NewsletterUpdateMessage {
                        server_id: msg.server_id,
                        reactions,
                    },
                )
            })
            .collect::<PyResult<Vec<_>>>()?;
        let data = NewsletterLiveUpdateData::new(
            Py::new(py, JID::from(self.inner.newsletter_jid.clone()))?,
            messages,
        );
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}

impl From<wacore::types::events::NewsletterLiveUpdate> for EvNewsletterLiveUpdate {
    fn from(event: wacore::types::events::NewsletterLiveUpdate) -> Self {
        EvNewsletterLiveUpdate::new(event)
    }
}

#[pyclass(frozen)]
pub struct DeleteChatUpdateData {
    #[pyo3(get)]
    jid: Py<JID>,
    #[pyo3(get)]
    delete_media: bool,
    #[pyo3(get)]
    timestamp: Py<PyDateTime>,
    action_cache: OnceLock<Py<PyAny>>,
    action: Box<waproto::whatsapp::sync_action_value::DeleteChatAction>,
    #[pyo3(get)]
    from_full_sync: bool,
}

#[pymethods]
impl DeleteChatUpdateData {
    #[getter]
    fn action(&self, py: Python<'_>) -> PyResult<Py<PyAny>> {
        if let Some(cache) = self.action_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let proto_instance = from_string_to_python_proto(
            py,
            get_proto_delete_chat_action_proto_type(py)?,
            self.action.as_ref().encode_to_vec().as_slice(),
        )?;
        let _ = self.action_cache.set(proto_instance.clone_ref(py));
        Ok(proto_instance)
    }
}

#[pyclass(frozen)]
pub struct EvDeleteChatUpdate {
    inner: wacore::types::events::DeleteChatUpdate,
    data_cache: OnceLock<Py<DeleteChatUpdateData>>,
}
impl EvDeleteChatUpdate {
    pub fn new(inner: wacore::types::events::DeleteChatUpdate) -> Self {
        Self {
            inner,
            data_cache: OnceLock::new(),
        }
    }
}
impl From<wacore::types::events::DeleteChatUpdate> for EvDeleteChatUpdate {
    fn from(event: wacore::types::events::DeleteChatUpdate) -> Self {
        EvDeleteChatUpdate::new(event)
    }
}
#[pymethods]
impl EvDeleteChatUpdate {
    #[getter]
    fn data(&self, py: Python<'_>) -> PyResult<Py<DeleteChatUpdateData>> {
        if let Some(cache) = self.data_cache.get() {
            return Ok(cache.clone_ref(py));
        }
        let dtime = timestamp_to_py_datetime(py, self.inner.timestamp)?;
        let data = DeleteChatUpdateData {
            jid: Py::new(py, JID::from(self.inner.jid.clone()))?,
            delete_media: self.inner.delete_media,
            timestamp: dtime,
            action: self.inner.action.clone(),
            from_full_sync: self.inner.sync_origin.is_full_sync(),
            action_cache: OnceLock::new(),
        };
        let py_data = Py::new(py, data)?;
        let _ = self.data_cache.set(py_data.clone_ref(py));
        Ok(py_data)
    }
}
