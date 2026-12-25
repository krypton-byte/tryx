use pyo3::prelude::*;
use tracing::{debug, info};
use pyo3::types::PyType;
use pyo3::PyTypeInfo;
use super::types::{
    EvArchiveUpdate,
    EvBusinessStatusUpdate,
    EvChatPresence,
    EvClientOutDated,
    EvConnectFailure,
    EvConnected,
    EvContactNumberChanged,
    EvContactSyncRequested,
    EvContactUpdate,
    EvContactUpdated,
    EvDeleteChatUpdate,
    EvDeleteMessageForMeUpdate,
    EvDeviceListUpdate,
    EvDisappearingModeChanged,
    EvDisconnected,
    EvGroupInfoUpdate,
    EvHistorySync,
    EvJoinedGroup,
    EvLoggedOut,
    EvMarkChatAsReadUpdate,
    EvMessage,
    EvMuteUpdate,
    EvNewsletterLiveUpdate,
    EvNotification,
    EvOfflineSyncCompleted,
    EvOfflineSyncPreview,
    EvPairError,
    EvPairSuccess,
    EvPairingCode,
    EvPairingQrCode,
    EvPictureUpdate,
    EvPinUpdate,
    EvPresence,
    EvPushNameUpdate,
    EvQrScannedWithoutMultidevice,
    EvReceipt,
    EvSelfPushNameUpdated,
    EvStarUpdate,
    EvStreamError,
    EvStreamReplaced,
    EvTemporaryBan,
    EvUndecryptableMessage,
    EvUserAboutUpdate,
    EvIdentityChange,
    EvLockChatUpdate,
    EvFavoritesUpdate,
    EvStatusPrivacyUpdate,
    EvUnarchiveChatsSettingUpdate,
    EvDisableLinkPreviewsUpdate,
    EvContactRemoved,
    EvFavoriteStickerUpdate,
    EvRemoveRecentStickerUpdate,
    EvCallLogSync,
    EvReachoutTimelockUpdate,
    EvMissedCall,
    EvCallEndedElsewhere,
    EvCallLogHistory,
    EvPairingCodeRefresh,
    EvPairingCodeError,
    EvPairingQrCodesExhausted,
    EvQuickReplyUpdate,
    EvLabelEditUpdate,
    EvLabelAssociationUpdate,
    EvMessageLabelAssociationUpdate,
    EvClearChatUpdate,
    EvUserStatusMuteUpdate,
    EvDirtyState,
    EvOfflineSyncInterrupted,
    EvClientExpirationChanged,
    EvServerAck,
    EvAppStateSyncFailed,
    EvMexNotification,
    EvCompanionCodeRequest,
    EvFullHistorySyncOnDemandResponse,
    EvScheduledMessageRevealed,
    EvScheduledMessagePosted,
    EvChatThemeUpdate,
    EvNoteEditUpdate,
    EvDeviceAgentUpdate,
    EvChatAssignmentUpdate,
    EvUsernameSet,
    EvUsernameDelete,
    EvOwnUsernameUpdate,
    EvLabelSublistUpdate,
};
use crate::exceptions::UnsupportedEventType;

/// Generates the `Dispatcher` struct, `DispatchEvent` enum, and all associated
/// boilerplate from a single declarative list.
///
/// Each entry maps:
///   field, EnumVariant, "wire_name", EvPyClass, "log label", handler_fn
macro_rules! define_dispatcher {
    (
        $(
            $field:ident, $variant:ident, $name:expr, $ev_type:ty, $log_label:expr, $handler_fn:ident
        );+ $(;)?
    ) => {
        #[pyclass]
        pub struct Dispatcher {
            $( $field: Vec<Py<PyAny>>, )+
        }

        #[pyclass]
        pub struct EventDecorator {
            dispatcher: Py<Dispatcher>,
            event: DispatchEvent,
        }

        #[pymethods]
        impl EventDecorator {
            fn __call__(&self, py: Python<'_>, func: Py<PyAny>) -> PyResult<Py<PyAny>> {
                let total_handlers = {
                    let mut dispatcher = self.dispatcher.borrow_mut(py);
                    match self.event {
                        $( DispatchEvent::$variant => dispatcher.$field.push(func.clone_ref(py)), )+
                    }
                    dispatcher.handlers_for_event(self.event).len()
                };
                info!(
                    event = dispatch_event_name(self.event),
                    handlers = total_handlers,
                    "registered Python callback"
                );
                Ok(func)
            }
        }

        #[derive(Clone, Copy)]
        enum DispatchEvent {
            $( $variant, )+
        }

        impl Dispatcher {
            fn cloned_handlers(py: Python<'_>, handlers: &[Py<PyAny>]) -> Vec<Py<PyAny>> {
                handlers.iter().map(|h| h.clone_ref(py)).collect()
            }

            pub fn empty() -> Self {
                Self {
                    $( $field: Vec::new(), )+
                }
            }

            $(
                pub fn $handler_fn(&self, py: Python<'_>) -> Vec<Py<PyAny>> {
                    let handlers = Self::cloned_handlers(py, &self.$field);
                    debug!(handlers = handlers.len(), concat!("collected ", $log_label, " handlers"));
                    handlers
                }
            )+

            /// Alias kept for backward compatibility.
            pub fn logout_handlers(&self, py: Python<'_>) -> Vec<Py<PyAny>> {
                self.logged_out_handlers(py)
            }

            fn handlers_for_event(&self, event: DispatchEvent) -> &Vec<Py<PyAny>> {
                match event {
                    $( DispatchEvent::$variant => &self.$field, )+
                }
            }
        }

        fn dispatch_event_name(event: DispatchEvent) -> &'static str {
            match event {
                $( DispatchEvent::$variant => $name, )+
            }
        }

        fn dispatch_event_from_type(py: Python, event_type: &Bound<PyAny>) -> PyResult<DispatchEvent> {
            let event_type = event_type.cast::<PyType>()?;
            $(
                if event_type.is_subclass(&<$ev_type>::type_object(py))? {
                    return Ok(DispatchEvent::$variant);
                }
            )+
            Err(PyErr::new::<UnsupportedEventType, _>("Unsupported event type"))
        }

        #[pymethods]
        impl Dispatcher {
            #[new]
            fn new() -> Self {
                Self::empty()
            }

            /// Returns a stateless callable decorator for the given event class.
            ///
            /// ```python
            /// @dispatcher.on(EvMessage)
            /// async def handler(client, event): ...
            /// ```
            fn on(slf: Py<Self>, py: Python, event_type: &Bound<PyAny>) -> PyResult<EventDecorator> {
                let event = dispatch_event_from_type(py, event_type)?;
                info!(event = dispatch_event_name(event), "created event decorator");
                Ok(EventDecorator {
                    dispatcher: slf,
                    event,
                })
            }
        }
    };
}

// ── Single source of truth for all dispatcher events ─────────────────────
// field, EnumVariant, "wire_name", EvPyClass, "log label", handler_method
define_dispatcher! {
    connected,                       Connected,                     "connected",                       EvConnected,                     "connected",                      connected_handlers;
    disconnected,                    Disconnected,                  "disconnected",                    EvDisconnected,                  "disconnected",                   disconnected_handlers;
    logged_out,                      LoggedOut,                     "logged_out",                      EvLoggedOut,                     "logged out",                     logged_out_handlers;
    pair_success,                    PairSuccess,                   "pair_success",                    EvPairSuccess,                   "pair success",                   pair_success_handlers;
    pair_error,                      PairError,                     "pair_error",                      EvPairError,                     "pair error",                     pair_error_handlers;
    pairing_qr_code,                 PairingQrCode,                 "pairing_qr_code",                 EvPairingQrCode,                 "pairing QR",                     pairing_qr_handlers;
    pairing_code,                    PairingCode,                   "pairing_code",                    EvPairingCode,                   "pairing code",                   pairing_code_handlers;
    qr_scanned_without_multidevice,  QrScannedWithoutMultidevice,   "qr_scanned_without_multidevice",  EvQrScannedWithoutMultidevice,   "QR scanned without multidevice", qr_scanned_without_multidevice_handlers;
    client_outdated,                 ClientOutDated,                "client_outdated",                 EvClientOutDated,                "client outdated",                client_outdated_handlers;
    message,                         Message,                       "message",                         EvMessage,                       "message",                        message_handlers;
    receipt,                         Receipt,                       "receipt",                         EvReceipt,                       "receipt",                        receipt_handlers;
    undecryptable_message,           UndecryptableMessage,          "undecryptable_message",           EvUndecryptableMessage,          "undecryptable message",          undecryptable_message_handlers;
    notification,                    Notification,                  "notification",                    EvNotification,                  "notification",                   notification_handlers;
    chat_presence,                   ChatPresence,                  "chat_presence",                   EvChatPresence,                  "chat presence",                  chat_presence_handlers;
    presence,                        Presence,                      "presence",                        EvPresence,                      "presence",                       presence_handlers;
    picture_update,                  PictureUpdate,                 "picture_update",                  EvPictureUpdate,                 "picture update",                 picture_update_handlers;
    user_about_update,               UserAboutUpdate,               "user_about_update",               EvUserAboutUpdate,               "user about update",              user_about_update_handlers;
    joined_group,                    JoinedGroup,                   "joined_group",                    EvJoinedGroup,                   "joined group",                   joined_group_handlers;
    group_info_update,               GroupInfoUpdate,               "group_info_update",               EvGroupInfoUpdate,               "group info update",              group_info_update_handlers;
    contact_update,                  ContactUpdate,                 "contact_update",                  EvContactUpdate,                 "contact update",                 contact_update_handlers;
    push_name_update,                RetiredPushNameUpdate,              "push_name_update",                EvPushNameUpdate,                "push name update",               push_name_update_handlers;
    self_push_name_update,           SelfPushNameUpdated,           "self_push_name_updated",          EvSelfPushNameUpdated,           "self push name updated",         self_push_name_updated_handlers;
    pin_update,                      PinUpdate,                     "pin_update",                      EvPinUpdate,                     "pin update",                     pin_update_handlers;
    mute_update,                     MuteUpdate,                    "mute_update",                     EvMuteUpdate,                    "mute update",                    mute_update_handlers;
    archive_update,                  ArchiveUpdate,                 "archive_update",                  EvArchiveUpdate,                 "archive update",                 archive_update_handlers;
    mark_chat_as_read_update,        MarkChatAsReadUpdate,          "mark_chat_as_read_update",        EvMarkChatAsReadUpdate,          "mark chat as read",              mark_chat_as_read_update_handlers;
    history_sync,                    HistorySync,                   "history_sync",                    EvHistorySync,                   "history sync",                   history_sync_handlers;
    offline_sync_preview,            OfflineSyncPreview,            "offline_sync_preview",            EvOfflineSyncPreview,            "offline sync preview",           offline_sync_preview_handlers;
    offline_sync_completed,          OfflineSyncCompleted,          "offline_sync_completed",          EvOfflineSyncCompleted,          "offline sync completed",         offline_sync_completed_handlers;
    device_list_update,              DeviceListUpdate,              "device_list_update",              EvDeviceListUpdate,              "device list update",             device_list_update_handlers;
    business_status_update,          BusinessStatusUpdate,          "business_status_update",          EvBusinessStatusUpdate,          "business status update",         business_status_update_handlers;
    stream_replaced,                 StreamReplaced,                "stream_replaced",                 EvStreamReplaced,                "stream replaced",                stream_replaced_handlers;
    temporary_ban,                   TemporaryBan,                  "temporary_ban",                   EvTemporaryBan,                  "temporary ban",                  temporary_ban_handlers;
    connect_failure,                 ConnectFailure,                "connect_failure",                 EvConnectFailure,                "connect failure",                connect_failure_handlers;
    stream_error,                    StreamError,                   "stream_error",                    EvStreamError,                   "stream error",                   stream_error_handlers;
    contact_number_changed,          ContactNumberChanged,          "contact_number_changed",          EvContactNumberChanged,          "contact number changed",         contact_number_changed_handlers;
    disappearing_mode_changed,       DisappearingModeChanged,       "disappearing_mode_changed",       EvDisappearingModeChanged,       "disappearing mode changed",      disappearing_mode_changed_handlers;
    contact_sync_requested,          ContactSyncRequested,          "contact_sync_requested",          EvContactSyncRequested,          "contact sync requested",         contact_sync_requested_handlers;
    contact_updated,                 ContactUpdated,                "contact_updated",                 EvContactUpdated,                "contact updated",                contact_updated_handlers;
    star_update,                     StarUpdate,                    "star_update",                     EvStarUpdate,                    "star update",                    star_update_handlers;
    newsletter_live_update,          NewsletterLiveUpdate,          "newsletter_live_update",          EvNewsletterLiveUpdate,          "newsletter live update",         newsletter_live_update_handlers;
    delete_chat_update,              DeleteChatUpdate,              "delete_chat_update",              EvDeleteChatUpdate,              "delete chat update",             delete_chat_update_handlers;
    delete_message_for_me_update,    DeleteMessageForMeUpdate,      "delete_message_for_me_update",    EvDeleteMessageForMeUpdate,      "delete message for me update",   delete_message_for_me_update_handlers;
    incoming_call,                   IncomingCall,                  "incoming_call",                  crate::clients::voip::IncomingCallEvent, "incoming call",                 incoming_call_handlers;
    identity_change,                 IdentityChange,                "identity_change",                EvIdentityChange,                "identity change",                identity_change_handlers;
    lock_chat_update,                LockChatUpdate,                "lock_chat_update",               EvLockChatUpdate,                "lock chat update",               lock_chat_update_handlers;
    favorites_update,                FavoritesUpdate,               "favorites_update",               EvFavoritesUpdate,               "favorites update",               favorites_update_handlers;
    status_privacy_update,           StatusPrivacyUpdate,           "status_privacy_update",          EvStatusPrivacyUpdate,           "status privacy update",          status_privacy_update_handlers;
    unarchive_chats_setting_update,  UnarchiveChatsSettingUpdate,   "unarchive_chats_setting_update", EvUnarchiveChatsSettingUpdate,   "unarchive chats setting update", unarchive_chats_setting_update_handlers;
    disable_link_previews_update,    DisableLinkPreviewsUpdate,     "disable_link_previews_update",   EvDisableLinkPreviewsUpdate,     "disable link previews update",   disable_link_previews_update_handlers;
    contact_removed,                 ContactRemoved,                "contact_removed",                EvContactRemoved,                "contact removed",                contact_removed_handlers;
    offline_sync_interrupted,        OfflineSyncInterrupted,        "offline_sync_interrupted",       EvOfflineSyncInterrupted,        "offline sync interrupted",       offline_sync_interrupted_handlers;
    client_expiration_changed,       ClientExpirationChanged,       "client_expiration_changed",      EvClientExpirationChanged,       "client expiration changed",      client_expiration_changed_handlers;
    server_ack,                      ServerAck,                     "server_ack",                     EvServerAck,                     "server ack",                     server_ack_handlers;
    app_state_sync_failed,           AppStateSyncFailed,            "app_state_sync_failed",          EvAppStateSyncFailed,            "app state sync failed",          app_state_sync_failed_handlers;
    mex_notification,                MexNotification,               "mex_notification",               EvMexNotification,               "mex notification",               mex_notification_handlers;
    favorite_sticker_update,         FavoriteStickerUpdate,         "favorite_sticker_update",        EvFavoriteStickerUpdate,         "favorite sticker update",        favorite_sticker_update_handlers;
    remove_recent_sticker_update,    RemoveRecentStickerUpdate,     "remove_recent_sticker_update",   EvRemoveRecentStickerUpdate,     "remove recent sticker update",   remove_recent_sticker_update_handlers;
    call_log_sync,                   CallLogSync,                   "call_log_sync",                  EvCallLogSync,                   "call log sync",                  call_log_sync_handlers;
    reachout_timelock_update,        ReachoutTimelockUpdate,        "reachout_timelock_update",       EvReachoutTimelockUpdate,        "reachout timelock update",       reachout_timelock_update_handlers;
    missed_call,                     MissedCall,                    "missed_call",                    EvMissedCall,                    "missed call",                    missed_call_handlers;
    call_ended_elsewhere,            CallEndedElsewhere,            "call_ended_elsewhere",           EvCallEndedElsewhere,            "call ended elsewhere",           call_ended_elsewhere_handlers;
    call_log_history,                CallLogHistory,                "call_log_history",               EvCallLogHistory,                "call log history",               call_log_history_handlers;
    pairing_code_refresh,            PairingCodeRefresh,            "pairing_code_refresh",           EvPairingCodeRefresh,            "pairing code refresh",           pairing_code_refresh_handlers;
    pairing_code_error,              PairingCodeError,              "pairing_code_error",             EvPairingCodeError,              "pairing code error",             pairing_code_error_handlers;
    pairing_qr_codes_exhausted,      PairingQrCodesExhausted,       "pairing_qr_codes_exhausted",     EvPairingQrCodesExhausted,       "pairing QR codes exhausted",     pairing_qr_codes_exhausted_handlers;
    quick_reply_update,              QuickReplyUpdate,              "quick_reply_update",             EvQuickReplyUpdate,              "quick reply update",             quick_reply_update_handlers;
    label_edit_update,               LabelEditUpdate,               "label_edit_update",              EvLabelEditUpdate,               "label edit update",              label_edit_update_handlers;
    label_association_update,        LabelAssociationUpdate,        "label_association_update",       EvLabelAssociationUpdate,        "label association update",       label_association_update_handlers;
    message_label_association_update, MessageLabelAssociationUpdate, "message_label_association_update", EvMessageLabelAssociationUpdate, "message label association update", message_label_association_update_handlers;
    clear_chat_update,               ClearChatUpdate,               "clear_chat_update",              EvClearChatUpdate,               "clear chat update",              clear_chat_update_handlers;
    user_status_mute_update,         UserStatusMuteUpdate,          "user_status_mute_update",        EvUserStatusMuteUpdate,          "user status mute update",        user_status_mute_update_handlers;
    dirty_state,                     DirtyState,                    "dirty_state",                    EvDirtyState,                    "dirty state",                    dirty_state_handlers;
    companion_code_request,          CompanionCodeRequest,          "companion_code_request",         EvCompanionCodeRequest,          "companion code request",         companion_code_request_handlers;
    full_history_sync_on_demand_response, FullHistorySyncOnDemandResponse, "full_history_sync_on_demand_response", EvFullHistorySyncOnDemandResponse, "full history sync on demand response", full_history_sync_on_demand_response_handlers;
    scheduled_message_revealed,      ScheduledMessageRevealed,      "scheduled_message_revealed",     EvScheduledMessageRevealed,      "scheduled message revealed",     scheduled_message_revealed_handlers;
    scheduled_message_posted,        ScheduledMessagePosted,        "scheduled_message_posted",       EvScheduledMessagePosted,        "scheduled message posted",       scheduled_message_posted_handlers;
    chat_theme_update,               ChatThemeUpdate,               "chat_theme_update",              EvChatThemeUpdate,               "chat theme update",              chat_theme_update_handlers;
    note_edit_update,                NoteEditUpdate,                "note_edit_update",               EvNoteEditUpdate,                "note edit update",               note_edit_update_handlers;
    device_agent_update,             DeviceAgentUpdate,             "device_agent_update",            EvDeviceAgentUpdate,             "device agent update",            device_agent_update_handlers;
    chat_assignment_update,          ChatAssignmentUpdate,          "chat_assignment_update",         EvChatAssignmentUpdate,          "chat assignment update",         chat_assignment_update_handlers;
    username_set,                    UsernameSet,                   "username_set",                   EvUsernameSet,                   "username set",                   username_set_handlers;
    username_delete,                 UsernameDelete,                "username_delete",                EvUsernameDelete,                "username delete",                username_delete_handlers;
    own_username_update,             OwnUsernameUpdate,             "own_username_update",            EvOwnUsernameUpdate,             "own username update",            own_username_update_handlers;
    label_sublist_update,            LabelSublistUpdate,            "label_sublist_update",           EvLabelSublistUpdate,            "label sublist update",           label_sublist_update_handlers;
}
