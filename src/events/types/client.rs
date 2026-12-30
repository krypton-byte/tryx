#[pyclass(frozen)]
pub struct DeviceProp {
    #[pyo3(get)]
    pub name: String,
    #[pyo3(get)]
    pub manufacturer: String,
    #[pyo3(get)]
    pub model: String,
    #[pyo3(get)]
    pub os_version: String,
}

/// Defines a lazy, `OnceLock`-cached event wrapper (`Ev*`) and its materialized
/// Python payload (`*Data`).
///
/// - Both `$ev_name` and `$data_name` are `#[pyclass(frozen)]` to avoid PyO3's
///   per-access runtime borrow-check overhead.
/// - `$rust_ty` is stored inline inside `Mutex<Option<$rust_ty>>` (no extra
///   `Box` heap allocation).
/// - Fast path on `.data` is a lock-free `OnceLock::get()`.
/// - Cold path moves fields out of `$rust_ty` (zero `.clone()` on owned
///   `String`/`Vec`/`Jid`) and immediately drops the Rust event so memory is
///   not held twice.
macro_rules! define_lazy_event {
    (
        $ev_name:ident,
        $data_name:ident,
        $rust_ty:ty,
        { $( $field:ident : $field_ty:ty ),+ $(,)? },
        |$py:ident, $src:ident| $build:block
    ) => {
        #[pyclass(frozen)]
        pub struct $data_name {
            $(
                #[pyo3(get)]
                pub $field: $field_ty,
            )+
        }

        #[pyclass(frozen)]
        pub struct $ev_name {
            inner: std::sync::Mutex<Option<$rust_ty>>,
            data_cached: OnceLock<Py<$data_name>>,
        }

        impl $ev_name {
            #[inline]
            pub fn new(inner: $rust_ty) -> Self {
                Self {
                    inner: std::sync::Mutex::new(Some(inner)),
                    data_cached: OnceLock::new(),
                }
            }
        }

        impl From<$rust_ty> for $ev_name {
            #[inline]
            fn from(event: $rust_ty) -> Self {
                Self::new(event)
            }
        }

        #[pymethods]
        impl $ev_name {
            #[getter]
            fn data(&self, $py: Python<'_>) -> PyResult<Py<$data_name>> {
                if let Some(cached) = self.data_cached.get() {
                    return Ok(cached.clone_ref($py));
                }
                let mut guard = self
                    .inner
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                if let Some(cached) = self.data_cached.get() {
                    return Ok(cached.clone_ref($py));
                }
                let $src = guard.take().ok_or_else(|| {
                    PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                        "event payload already consumed",
                    )
                })?;
                let data: $data_name = $build?;
                let py_data = Py::new($py, data)?;
                let _ = self.data_cached.set(py_data.clone_ref($py));
                Ok(py_data)
            }
        }
    };
}

define_lazy_event!(
    EvIdentityChange,
    IdentityChangeData,
    wacore::types::events::IdentityChange,
    {
        user: Py<JID>,
        lid_user: Option<Py<JID>>,
        implicit: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(IdentityChangeData {
            user: Py::new(py, JID::from(ev.user))?,
            lid_user: ev.lid_user.map(|j| Py::new(py, JID::from(j))).transpose()?,
            implicit: ev.implicit,
        })
    }
);

define_lazy_event!(
    EvLockChatUpdate,
    LockChatUpdateData,
    wacore::types::events::LockChatUpdate,
    {
        jid: Py<JID>,
        locked: Option<bool>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(LockChatUpdateData {
            jid: Py::new(py, JID::from(ev.jid))?,
            locked: ev.action.locked,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvFavoritesUpdate,
    FavoritesUpdateData,
    wacore::types::events::FavoritesUpdate,
    {
        favorite_ids: Vec<String>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(FavoritesUpdateData {
            favorite_ids: ev
                .action
                .favorites
                .into_iter()
                .filter_map(|f| f.id)
                .collect(),
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvStatusPrivacyUpdate,
    StatusPrivacyUpdateData,
    wacore::types::events::StatusPrivacyUpdate,
    {
        mode: Option<i32>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(StatusPrivacyUpdateData {
            mode: ev.action.mode.map(|m| m.to_i32()),
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvUnarchiveChatsSettingUpdate,
    UnarchiveChatsSettingUpdateData,
    wacore::types::events::UnarchiveChatsSettingUpdate,
    {
        unarchive_chats: bool,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(UnarchiveChatsSettingUpdateData {
            unarchive_chats: ev.unarchive_chats,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvDisableLinkPreviewsUpdate,
    DisableLinkPreviewsUpdateData,
    wacore::types::events::DisableLinkPreviewsUpdate,
    {
        previews_disabled: bool,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(DisableLinkPreviewsUpdateData {
            previews_disabled: ev.previews_disabled,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvContactRemoved,
    ContactRemovedData,
    wacore::types::events::ContactRemoved,
    {
        jid: Py<JID>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(ContactRemovedData {
            jid: Py::new(py, JID::from(ev.jid))?,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvOfflineSyncInterrupted,
    OfflineSyncInterruptedData,
    wacore::types::events::OfflineSyncInterrupted,
    {
        total: i32,
        delivered: i32
    },
    |_py, ev| {
        Ok::<_, PyErr>(OfflineSyncInterruptedData {
            total: ev.total,
            delivered: ev.delivered,
        })
    }
);

define_lazy_event!(
    EvClientExpirationChanged,
    ClientExpirationChangedData,
    wacore::types::events::ClientExpirationChanged,
    {
        expires_at: Option<i64>,
        version: (u32, u32, u32),
        withdrawn: bool
    },
    |_py, ev| {
        Ok::<_, PyErr>(ClientExpirationChangedData {
            expires_at: ev.expires_at,
            version: ev.version,
            withdrawn: ev.withdrawn,
        })
    }
);

define_lazy_event!(
    EvServerAck,
    ServerAckData,
    wacore::types::events::ServerAck,
    {
        id: String,
        class: Option<String>,
        from_: Option<Py<JID>>,
        error: Option<String>
    },
    |py, ev| {
        Ok::<_, PyErr>(ServerAckData {
            id: ev.id,
            class: ev.class,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            error: ev.error,
        })
    }
);

define_lazy_event!(
    EvAppStateSyncFailed,
    AppStateSyncFailedData,
    wacore::types::events::AppStateSyncFailed,
    {
        fatal: Vec<String>,
        retryable: Vec<String>,
        skipped: Vec<String>,
        connected: bool
    },
    |_py, ev| {
        Ok::<_, PyErr>(AppStateSyncFailedData {
            fatal: ev.fatal,
            retryable: ev.retryable,
            skipped: ev.skipped,
            connected: ev.connected,
        })
    }
);

define_lazy_event!(
    EvMexNotification,
    MexNotificationData,
    wacore::types::events::MexNotification,
    {
        op_name: String,
        from_: Option<Py<JID>>,
        stanza_id: Option<String>,
        offline: Option<String>,
        payload_json: String
    },
    |py, ev| {
        Ok::<_, PyErr>(MexNotificationData {
            op_name: ev.op_name,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            stanza_id: ev.stanza_id,
            offline: ev.offline,
            payload_json: ev.payload.to_string(),
        })
    }
);

define_lazy_event!(
    EvFavoriteStickerUpdate,
    FavoriteStickerUpdateData,
    wacore::types::events::FavoriteStickerUpdate,
    {
        filehash: String,
        is_favorite: Option<bool>,
        direct_path: Option<String>,
        mimetype: Option<String>,
        width: Option<u32>,
        height: Option<u32>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(FavoriteStickerUpdateData {
            filehash: ev.filehash,
            is_favorite: ev.action.is_favorite,
            direct_path: ev.action.direct_path,
            mimetype: ev.action.mimetype,
            width: ev.action.width,
            height: ev.action.height,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvRemoveRecentStickerUpdate,
    RemoveRecentStickerUpdateData,
    wacore::types::events::RemoveRecentStickerUpdate,
    {
        filehash: String,
        last_sticker_sent_ts: Option<i64>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(RemoveRecentStickerUpdateData {
            filehash: ev.filehash,
            last_sticker_sent_ts: ev.action.last_sticker_sent_ts,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvCallLogSync,
    CallLogSyncData,
    wacore::types::events::CallLogSync,
    {
        call_creator_jid: Py<JID>,
        call_id: String,
        from_me: bool,
        is_video: Option<bool>,
        start_time: Option<i64>,
        duration: Option<i64>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(CallLogSyncData {
            call_creator_jid: Py::new(py, JID::from(ev.call_creator_jid))?,
            call_id: ev.call_id,
            from_me: ev.from_me,
            is_video: ev.record.is_video,
            start_time: ev.record.start_time,
            duration: ev.record.duration,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvReachoutTimelockUpdate,
    ReachoutTimelockUpdateData,
    wacore::types::events::ReachoutTimelockUpdate,
    {
        is_active: Option<bool>,
        time_enforcement_ends: Option<String>,
        from_: Option<Py<JID>>,
        stanza_id: Option<String>,
        offline: Option<String>
    },
    |py, ev| {
        Ok::<_, PyErr>(ReachoutTimelockUpdateData {
            is_active: ev.state.is_active,
            time_enforcement_ends: ev.state.time_enforcement_ends,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            stanza_id: ev.stanza_id,
            offline: ev.offline,
        })
    }
);

define_lazy_event!(
    EvMissedCall,
    MissedCallData,
    wacore::types::call::MissedCall,
    {
        from_: Py<JID>,
        call_id: String,
        timestamp: Py<PyDateTime>,
        reason: String
    },
    |py, ev| {
        Ok::<_, PyErr>(MissedCallData {
            from_: Py::new(py, JID::from(ev.from))?,
            call_id: ev.call_id,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            reason: format!("{:?}", ev.reason),
        })
    }
);

define_lazy_event!(
    EvCallEndedElsewhere,
    CallEndedElsewhereData,
    wacore::types::call::CallEndedElsewhere,
    {
        from_: Py<JID>,
        call_id: String,
        timestamp: Py<PyDateTime>,
        outcome: String
    },
    |py, ev| {
        Ok::<_, PyErr>(CallEndedElsewhereData {
            from_: Py::new(py, JID::from(ev.from))?,
            call_id: ev.call_id,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            outcome: format!("{:?}", ev.outcome),
        })
    }
);

define_lazy_event!(
    EvCallLogHistory,
    CallLogHistoryData,
    wacore::types::events::CallLogHistory,
    {
        call_creator_jid: Option<Py<JID>>,
        call_id: Option<String>,
        from_me: Option<bool>,
        is_video: Option<bool>,
        start_time: Option<i64>,
        duration: Option<i64>,
        timestamp: Option<Py<PyDateTime>>,
        sync_type: Option<i32>,
        chunk_order: Option<u32>
    },
    |py, ev| {
        Ok::<_, PyErr>(CallLogHistoryData {
            call_creator_jid: ev
                .call_creator_jid
                .map(|j| Py::new(py, JID::from(j)))
                .transpose()?,
            call_id: ev.record.call_id,
            from_me: ev.from_me,
            is_video: ev.record.is_video,
            start_time: ev.record.start_time,
            duration: ev.record.duration,
            timestamp: ev
                .timestamp
                .map(|ts| timestamp_to_py_datetime(py, ts))
                .transpose()?,
            sync_type: ev.sync_type,
            chunk_order: ev.chunk_order,
        })
    }
);

define_lazy_event!(
    EvPairingCodeRefresh,
    PairingCodeRefreshData,
    wacore::types::events::PairingCodeRefresh,
    {
        force_manual: bool
    },
    |_py, ev| {
        Ok::<_, PyErr>(PairingCodeRefreshData {
            force_manual: ev.force_manual,
        })
    }
);

define_lazy_event!(
    EvPairingCodeError,
    PairingCodeErrorData,
    wacore::types::events::PairingCodeError,
    {
        rejection: Option<String>,
        backoff_secs: Option<f64>,
        error: String
    },
    |_py, ev| {
        Ok::<_, PyErr>(PairingCodeErrorData {
            rejection: ev.rejection.map(|r| format!("{r:?}")),
            backoff_secs: ev.backoff.map(|d| d.as_secs_f64()),
            error: ev.error,
        })
    }
);

define_lazy_event!(
    EvPairingQrCodesExhausted,
    PairingQrCodesExhaustedData,
    wacore::types::events::PairingQrCodesExhausted,
    {
        disconnected: bool
    },
    |_py, ev| {
        Ok::<_, PyErr>(PairingQrCodesExhaustedData {
            disconnected: ev.disconnected,
        })
    }
);

define_lazy_event!(
    EvQuickReplyUpdate,
    QuickReplyUpdateData,
    wacore::types::events::QuickReplyUpdate,
    {
        id: String,
        shortcut: Option<String>,
        message: Option<String>,
        keywords: Vec<String>,
        count: Option<i32>,
        deleted: Option<bool>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(QuickReplyUpdateData {
            id: ev.id,
            shortcut: ev.action.shortcut,
            message: ev.action.message,
            keywords: ev.action.keywords,
            count: ev.action.count,
            deleted: ev.action.deleted,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvLabelEditUpdate,
    LabelEditUpdateData,
    wacore::types::events::LabelEditUpdate,
    {
        label_id: String,
        name: Option<String>,
        color: Option<i32>,
        predefined_id: Option<i32>,
        deleted: Option<bool>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(LabelEditUpdateData {
            label_id: ev.label_id,
            name: ev.action.name,
            color: ev.action.color,
            predefined_id: ev.action.predefined_id,
            deleted: ev.action.deleted,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvLabelAssociationUpdate,
    LabelAssociationUpdateData,
    wacore::types::events::LabelAssociationUpdate,
    {
        label_id: String,
        chat_jid: Py<JID>,
        labeled: Option<bool>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(LabelAssociationUpdateData {
            label_id: ev.label_id,
            chat_jid: Py::new(py, JID::from(ev.chat_jid))?,
            labeled: ev.action.labeled,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvMessageLabelAssociationUpdate,
    MessageLabelAssociationUpdateData,
    wacore::types::events::MessageLabelAssociationUpdate,
    {
        label_id: String,
        chat_jid: Py<JID>,
        message_id: String,
        labeled: Option<bool>,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(MessageLabelAssociationUpdateData {
            label_id: ev.label_id,
            chat_jid: Py::new(py, JID::from(ev.chat_jid))?,
            message_id: ev.message_id,
            labeled: ev.action.labeled,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvClearChatUpdate,
    ClearChatUpdateData,
    wacore::types::events::ClearChatUpdate,
    {
        jid: Py<JID>,
        delete_starred: bool,
        delete_media: bool,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(ClearChatUpdateData {
            jid: Py::new(py, JID::from(ev.jid))?,
            delete_starred: ev.delete_starred,
            delete_media: ev.delete_media,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvUserStatusMuteUpdate,
    UserStatusMuteUpdateData,
    wacore::types::events::UserStatusMuteUpdate,
    {
        jid: Py<JID>,
        muted: bool,
        timestamp: Py<PyDateTime>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(UserStatusMuteUpdateData {
            jid: Py::new(py, JID::from(ev.jid))?,
            muted: ev.muted,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvDirtyState,
    DirtyStateData,
    wacore::types::events::DirtyState,
    {
        dirty_type: String,
        timestamp: Option<u64>
    },
    |_py, ev| {
        Ok::<_, PyErr>(DirtyStateData {
            dirty_type: format!("{:?}", ev.dirty_type),
            timestamp: ev.timestamp,
        })
    }
);

define_lazy_event!(
    EvCompanionCodeRequest,
    CompanionCodeRequestData,
    wacore::types::events::CompanionCodeRequest,
    {
        platform: Option<String>,
        display: Option<String>,
        timeout_secs: u64
    },
    |_py, ev| {
        Ok::<_, PyErr>(CompanionCodeRequestData {
            platform: ev.platform.as_ref().map(|p| format!("{p:?}")),
            display: ev.display,
            timeout_secs: ev.timeout.as_secs(),
        })
    }
);

define_lazy_event!(
    EvFullHistorySyncOnDemandResponse,
    FullHistorySyncOnDemandResponseData,
    wacore::types::events::FullHistorySyncOnDemandResponse,
    {
        request_id: Option<String>,
        stanza_id: Option<String>,
        response_code: Option<String>
    },
    |_py, ev| {
        Ok::<_, PyErr>(FullHistorySyncOnDemandResponseData {
            request_id: ev.request_id,
            stanza_id: ev.stanza_id,
            response_code: ev.response_code.as_ref().map(|c| format!("{c:?}")),
        })
    }
);

define_lazy_event!(
    EvScheduledMessageRevealed,
    ScheduledMessageRevealedData,
    wacore::types::events::ScheduledMessageRevealed,
    {
        reveal_key_id: String,
        chat: Option<Py<JID>>,
        scheduled_at: Option<u64>
    },
    |py, ev| {
        Ok::<_, PyErr>(ScheduledMessageRevealedData {
            reveal_key_id: ev.reveal_key_id.to_string(),
            chat: ev.chat.map(|j| Py::new(py, JID::from(j))).transpose()?,
            scheduled_at: ev.scheduled_at,
        })
    }
);

define_lazy_event!(
    EvScheduledMessagePosted,
    ScheduledMessagePostedData,
    wacore::types::events::ScheduledMessagePosted,
    {
        reveal_key_id: String,
        status: String,
        was_posted: bool
    },
    |_py, ev| {
        let was_posted = ev.was_posted();
        Ok::<_, PyErr>(ScheduledMessagePostedData {
            reveal_key_id: ev.reveal_key_id.to_string(),
            status: ev.status.to_string(),
            was_posted,
        })
    }
);

define_lazy_event!(
    EvChatThemeUpdate,
    ChatThemeUpdateData,
    wacore::types::events::ChatThemeUpdate,
    {
        chat: Py<JID>,
        sender: Py<JID>,
        message_id: String,
        timestamp: Py<PyDateTime>,
        setting_timestamp_ms: Option<i64>,
        clear_theme: bool,
        is_from_me: bool,
        theme_json: Option<String>
    },
    |py, ev| {
        let theme_json = ev.theme.as_ref().and_then(|t| serde_json::to_string(t).ok());
        Ok::<_, PyErr>(ChatThemeUpdateData {
            chat: Py::new(py, JID::from(ev.chat))?,
            sender: Py::new(py, JID::from(ev.sender))?,
            message_id: ev.message_id.to_string(),
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            setting_timestamp_ms: ev.setting_timestamp_ms,
            clear_theme: ev.clear_theme,
            is_from_me: ev.is_from_me,
            theme_json,
        })
    }
);

define_lazy_event!(
    EvNoteEditUpdate,
    NoteEditUpdateData,
    wacore::types::events::NoteEditUpdate,
    {
        id: String,
        timestamp: Py<PyDateTime>,
        action_timestamp: Option<Py<PyDateTime>>,
        from_full_sync: bool,
        action: Py<PyAny>
    },
    |py, ev| {
        let proto_type = crate::events::proto_cache::proto_note_edit_action(py)?;
        let bytes = ev.action.encode_to_vec();
        let action = from_string_to_python_proto(py, proto_type, &bytes)?;
        Ok::<_, PyErr>(NoteEditUpdateData {
            id: ev.id,
            timestamp: timestamp_to_py_datetime(py, ev.timestamp)?,
            action_timestamp: ev
                .action_timestamp
                .map(|t| timestamp_to_py_datetime(py, t))
                .transpose()?,
            from_full_sync: ev.sync_origin.is_full_sync(),
            action,
        })
    }
);

define_lazy_event!(
    EvDeviceAgentUpdate,
    DeviceAgentUpdateData,
    wacore::types::events::DeviceAgentUpdate,
    {
        agent_id: String,
        agent_name: Option<String>,
        device_id: Option<i32>,
        deleted: bool,
        is_me: bool,
        from_full_sync: bool
    },
    |_py, ev| {
        let (agent_name, device_id, deleted, is_me) = match ev.agent {
            Some(a) => (Some(a.name), a.device_id, a.deleted, a.is_me),
            None => (None, None, false, false),
        };
        Ok::<_, PyErr>(DeviceAgentUpdateData {
            agent_id: ev.agent_id,
            agent_name,
            device_id,
            deleted,
            is_me,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvChatAssignmentUpdate,
    ChatAssignmentUpdateData,
    wacore::types::events::ChatAssignmentUpdate,
    {
        chat_jid: Py<JID>,
        agent_id: Option<String>,
        from_full_sync: bool
    },
    |py, ev| {
        Ok::<_, PyErr>(ChatAssignmentUpdateData {
            chat_jid: Py::new(py, JID::from(ev.chat_jid))?,
            agent_id: ev.agent_id,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);

define_lazy_event!(
    EvUsernameSet,
    UsernameSetData,
    wacore::types::events::UsernameSet,
    {
        lid: Py<JID>,
        username: String,
        from_: Option<Py<JID>>,
        stanza_id: Option<String>,
        offline: Option<String>
    },
    |py, ev| {
        Ok::<_, PyErr>(UsernameSetData {
            lid: Py::new(py, JID::from(ev.lid))?,
            username: ev.username,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            stanza_id: ev.stanza_id,
            offline: ev.offline,
        })
    }
);

define_lazy_event!(
    EvUsernameDelete,
    UsernameDeleteData,
    wacore::types::events::UsernameDelete,
    {
        lid: Py<JID>,
        display_name: Option<String>,
        from_: Option<Py<JID>>,
        stanza_id: Option<String>,
        offline: Option<String>
    },
    |py, ev| {
        Ok::<_, PyErr>(UsernameDeleteData {
            lid: Py::new(py, JID::from(ev.lid))?,
            display_name: ev.display_name,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            stanza_id: ev.stanza_id,
            offline: ev.offline,
        })
    }
);

define_lazy_event!(
    EvOwnUsernameUpdate,
    OwnUsernameUpdateData,
    wacore::types::events::OwnUsernameUpdate,
    {
        lid: Py<JID>,
        username: Option<String>,
        state: Option<String>,
        key: Option<String>,
        context: Option<String>,
        from_: Option<Py<JID>>,
        stanza_id: Option<String>,
        offline: Option<String>
    },
    |py, ev| {
        let (username, state, key, context) = match ev.info {
            Some(i) => (i.username, i.state, i.key, i.context),
            None => (None, None, None, None),
        };
        Ok::<_, PyErr>(OwnUsernameUpdateData {
            lid: Py::new(py, JID::from(ev.lid))?,
            username,
            state,
            key,
            context,
            from_: ev.from.map(|j| Py::new(py, JID::from(j))).transpose()?,
            stanza_id: ev.stanza_id,
            offline: ev.offline,
        })
    }
);

define_lazy_event!(
    EvLabelSublistUpdate,
    LabelSublistUpdateData,
    wacore::types::events::LabelSublistUpdate,
    {
        predefined_id: i32,
        chat_jid: Py<JID>,
        change: String,
        sub_list_id: Option<i32>,
        action_timestamp: Option<Py<PyDateTime>>,
        from_full_sync: bool
    },
    |py, ev| {
        let (change, sub_list_id) = match ev.change {
            wacore::types::events::LabelSublistChange::Upsert { sub_list_id } => {
                ("upsert".to_string(), Some(sub_list_id))
            }
            wacore::types::events::LabelSublistChange::Remove => ("remove".to_string(), None),
            _ => ("unknown".to_string(), None),
        };
        Ok::<_, PyErr>(LabelSublistUpdateData {
            predefined_id: ev.predefined_id,
            chat_jid: Py::new(py, JID::from(ev.chat_jid))?,
            change,
            sub_list_id,
            action_timestamp: ev
                .action_timestamp
                .map(|t| timestamp_to_py_datetime(py, t))
                .transpose()?,
            from_full_sync: ev.sync_origin.is_full_sync(),
        })
    }
);
