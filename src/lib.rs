use pyo3::prelude::*;

pub mod voip;
use self::voip::{AudioPlayer, VideoPlayer};

use self::clients::tryx_client::TryxClient;
use self::clients::voip::{CallHandle, IncomingCallEvent, VoipClient};
use self::clients::scheduled::{ScheduledClient, ScheduledSendResult};
use self::clients::chat_themes::ChatThemesClient;
use self::clients::assignments::{AssignmentsClient, BusinessAgentInfo};
use self::clients::tryx::Tryx;
use self::clients::advanced::AdvancedClient;
use self::clients::bots::BotsClient;
use self::clients::quick_replies::QuickRepliesClient;
use self::clients::business::BusinessClient;
use self::clients::chat_actions::ChatActionsClient;
use self::clients::chatstate::ChatstateClient;
use self::clients::comments::CommentsClient;
use self::clients::community::CommunityClient;
use self::clients::contacts::ContactClient;
use self::clients::events::{EventResponse, EventsClient};
use self::clients::labels::LabelsClient;
use self::clients::mex::MexClient;
use self::clients::settings::{AppStateResyncReport, SettingsClient};
use self::clients::blocking::BlockingClient;
use self::clients::groups::GroupsClient;
use self::clients::newsletter::NewsletterClient;
use self::clients::polls::PollsClient;
use self::clients::presence::PresenceClient;
use self::clients::privacy::PrivacyClient;
use self::clients::profile::ProfileClient;
use self::clients::status::StatusClient;
use self::helpers::blocking::BlockingHelpers;
use self::helpers::chatstate::ChatstateHelpers;
use self::helpers::groups::GroupsHelpers;
use self::helpers::newsletter::NewsletterHelpers;
use self::helpers::polls::PollsHelpers;
use self::helpers::presence::PresenceHelpers;
use self::helpers::status::StatusHelpers;
use self::events::dispatcher::Dispatcher;
use self::events::types::{
    BusinessStatusUpdateData,
    BusinessStatusUpdateType,
    ChatPresence,
    ChatPresenceMedia,
    ContactUpdateData,
    DecryptFailMode,
    DeleteChatUpdateData,
    DeleteMessageForMeUpdateData,
    DeviceListUpdateType,
    DeviceNotificationInfo,
    EvArchiveUpdateData,
    EvArchiveUpdate,
    EvBusinessStatusUpdate,
    EvChatPresence,
    EvClientOutDated,
    EvConnectFailure,
    EvContactNumberChangedData,
    EvContactNumberChanged,
    EvContactSyncRequestedData,
    EvContactSyncRequested,
    EvConnected,
    EvContactUpdatedData,
    EvContactUpdated,
    EvContactUpdate,
    EvDeleteChatUpdate,
    EvDeleteMessageForMeUpdate,
    EvDeviceListUpdate,
    EvDisconnected,
    EvDisappearingModeChangedData,
    EvDisappearingModeChanged,
    EvGroupInfoUpdate,
    EvGroupUpdate,
    EvHistorySync,
    EvJoinedGroup,
    EvLoggedOut,
    EvMarkChatAsReadUpdate,
    EvMessage,
    EvMuteUpdate,
    EvNotification,
    EvOfflineSyncCompleted,
    EvOfflineSyncPreview,
    EvNewsletterLiveUpdate,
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
    EvStarUpdateData,
    EvStarUpdate,
    EvStreamError,
    EvStreamReplaced,
    EvTemporaryData,
    EvTemporaryBan,
    EvUndecryptableMessage,
    EvUserAboutUpdate,
    EvIdentityChange,
    IdentityChangeData,
    EvLockChatUpdate,
    LockChatUpdateData,
    EvFavoritesUpdate,
    FavoritesUpdateData,
    EvStatusPrivacyUpdate,
    StatusPrivacyUpdateData,
    EvUnarchiveChatsSettingUpdate,
    UnarchiveChatsSettingUpdateData,
    EvDisableLinkPreviewsUpdate,
    DisableLinkPreviewsUpdateData,
    EvContactRemoved,
    ContactRemovedData,
    EvOfflineSyncInterrupted,
    OfflineSyncInterruptedData,
    EvClientExpirationChanged,
    ClientExpirationChangedData,
    EvServerAck,
    ServerAckData,
    EvAppStateSyncFailed,
    AppStateSyncFailedData,
    EvMexNotification,
    MexNotificationData,
    EvFavoriteStickerUpdate,
    FavoriteStickerUpdateData,
    EvRemoveRecentStickerUpdate,
    RemoveRecentStickerUpdateData,
    EvCallLogSync,
    CallLogSyncData,
    EvReachoutTimelockUpdate,
    ReachoutTimelockUpdateData,
    EvMissedCall,
    MissedCallData,
    EvCallEndedElsewhere,
    CallEndedElsewhereData,
    EvCallLogHistory,
    CallLogHistoryData,
    EvPairingCodeRefresh,
    PairingCodeRefreshData,
    EvPairingCodeError,
    PairingCodeErrorData,
    EvPairingQrCodesExhausted,
    PairingQrCodesExhaustedData,
    EvQuickReplyUpdate,
    QuickReplyUpdateData,
    EvLabelEditUpdate,
    LabelEditUpdateData,
    EvLabelAssociationUpdate,
    LabelAssociationUpdateData,
    EvMessageLabelAssociationUpdate,
    MessageLabelAssociationUpdateData,
    EvClearChatUpdate,
    ClearChatUpdateData,
    EvUserStatusMuteUpdate,
    UserStatusMuteUpdateData,
    EvDirtyState,
    DirtyStateData,
    EvCompanionCodeRequest,
    CompanionCodeRequestData,
    EvFullHistorySyncOnDemandResponse,
    FullHistorySyncOnDemandResponseData,
    EvScheduledMessageRevealed,
    ScheduledMessageRevealedData,
    EvScheduledMessagePosted,
    ScheduledMessagePostedData,
    EvChatThemeUpdate,
    ChatThemeUpdateData,
    EvNoteEditUpdate,
    NoteEditUpdateData,
    EvDeviceAgentUpdate,
    DeviceAgentUpdateData,
    EvChatAssignmentUpdate,
    ChatAssignmentUpdateData,
    EvUsernameSet,
    UsernameSetData,
    EvUsernameDelete,
    UsernameDeleteData,
    EvOwnUsernameUpdate,
    OwnUsernameUpdateData,
    EvLabelSublistUpdate,
    LabelSublistUpdateData,
    GroupUpdateData,
    GroupNotificationAction,
    GroupParticipant as EventGroupParticipant,
    LazyConversation,
    MarkChatAsReadUpdateData,
    MessageData,
    MuteUpdateData,
    NewsletterLiveUpdateData,
    NewsletterLiveUpdateReaction,
    NewsletterUpdateMessage,
    OfflineSyncCompletedData,
    OfflineSyncData,
    PairSuccessData,
    PictureUpdateData,
    PinUpdateData,
    ReceiptType,
    TempBanReason,
    UnavailableType,
    UserAboutUpdateData,
    DeviceListUpdateData,
    EvPushNameUpdateData,
};
use self::backend::{BackendBase, SqliteStore, StoredDeviceSummary, store_types::*};
use self::exceptions::{EventDispatchError, FailedBuildClient, FailedToDecodeProto, HttpStatusError, PyPayloadBuildError, ServerRejectionError, TransportUnavailableError, UnsupportedBackend, UnsupportedEventType};
use self::types::{DeviceSentMeta, JID, LidPnEntry, MediaReuploadResult, MessageInfo, MessageSource, MsgBotInfo, MsgMetaInfo, ProfilePicture, SendResult, UploadResponse};
use self::wacore::download::MediaType;
use self::wacore::node::{Attrs, Node, NodeContent, NodeValue};
use self::wacore::stanza::{BusinessSubscription, KeyIndexInfo};
use self::wacore::iq::usync::{ContactInfo, IsOnWhatsAppResult, UserInfo, UsernameLookupUser};
use self::wacore::iq::community::{
    CommunitySubgroup,
    CreateCommunityOptions,
    CreateCommunityResult,
    GroupMetadata,
    GroupParticipant,
    GroupType,
    LinkSubgroupsResult,
    UnlinkSubgroupsResult,
};
use self::wacore::iq::newsletter::{
    NewsletterMessage,
    NewsletterMetadata,
    NewsletterReactionCount,
    NewsletterRole,
    NewsletterState,
    NewsletterVerification,
    NewsletterAdminInfo,
    NewsletterAdminProfile,
    NewsletterFollower,
};
use self::wacore::iq::groups::{
    CreateGroupOptions,
    CreateGroupResult,
    GroupInfo,
    GroupOverview,
    GroupParticipantOptions,
    JoinGroupResult,
    MemberAddMode,
    MemberLinkMode,
    MembershipApprovalMode,
    MembershipRequest,
    ParticipantChangeResponse,
};
use self::wacore::iq::status::{StatusPrivacySetting, StatusSendOptions};
use self::wacore::iq::chatstate::ChatStateType;
use self::wacore::iq::blocking::BlocklistEntry;
use self::wacore::iq::polls::PollOptionResult;
use self::wacore::iq::presence::PresenceStatus;
use self::wacore::iq::privacy::{
    DisallowedListAction,
    DisallowedListUpdate,
    DisallowedListUserEntry,
    PrivacyCategory,
    PrivacySetting,
    PrivacyValue,
};

/// A Python module implemented in Rust.
/// 
#[pymodule]
fn _tryx(_py: &Bound<PyModule>) -> PyResult<()> {
    // m.
    let client_module = PyModule::new(_py.py(), "client")?;
    client_module.add_class::<TryxClient>()?;
    client_module.add_class::<AudioPlayer>()?;
    client_module.add_class::<VideoPlayer>()?;
    client_module.add_class::<VoipClient>()?;
    client_module.add_class::<CallHandle>()?;
    client_module.add_class::<IncomingCallEvent>()?;
    client_module.add_class::<ScheduledClient>()?;
    client_module.add_class::<ScheduledSendResult>()?;
    client_module.add_class::<ChatThemesClient>()?;
    client_module.add_class::<AssignmentsClient>()?;
    client_module.add_class::<BusinessAgentInfo>()?;
    client_module.add_class::<QuickRepliesClient>()?;
    client_module.add_class::<ContactClient>()?;
    client_module.add_class::<ChatActionsClient>()?;
    client_module.add_class::<CommunityClient>()?;
    client_module.add_class::<NewsletterClient>()?;
    client_module.add_class::<GroupsClient>()?;
    client_module.add_class::<StatusClient>()?;
    client_module.add_class::<ChatstateClient>()?;
    client_module.add_class::<BlockingClient>()?;
    client_module.add_class::<PollsClient>()?;
    client_module.add_class::<PresenceClient>()?;
    client_module.add_class::<PrivacyClient>()?;
    client_module.add_class::<ProfileClient>()?;
    client_module.add_class::<AdvancedClient>()?;
    client_module.add_class::<LabelsClient>()?;
    client_module.add_class::<CommentsClient>()?;
    client_module.add_class::<EventsClient>()?;
    client_module.add_class::<SettingsClient>()?;
    client_module.add_class::<AppStateResyncReport>()?;
    client_module.add_class::<MexClient>()?;
    client_module.add_class::<BotsClient>()?;
    client_module.add_class::<BusinessClient>()?;
    client_module.add_class::<EventResponse>()?;
    client_module.add_class::<ContactInfo>()?;
    client_module.add_class::<IsOnWhatsAppResult>()?;
    client_module.add_class::<UserInfo>()?;
    client_module.add_class::<UsernameLookupUser>()?;
    client_module.add_class::<GroupType>()?;
    client_module.add_class::<CreateCommunityOptions>()?;
    client_module.add_class::<CreateCommunityResult>()?;
    client_module.add_class::<CommunitySubgroup>()?;
    client_module.add_class::<LinkSubgroupsResult>()?;
    client_module.add_class::<UnlinkSubgroupsResult>()?;
    client_module.add_class::<GroupParticipant>()?;
    client_module.add_class::<GroupMetadata>()?;
    client_module.add_class::<NewsletterVerification>()?;
    client_module.add_class::<NewsletterState>()?;
    client_module.add_class::<NewsletterRole>()?;
    client_module.add_class::<NewsletterReactionCount>()?;
    client_module.add_class::<NewsletterMetadata>()?;
    client_module.add_class::<NewsletterAdminInfo>()?;
    client_module.add_class::<NewsletterAdminProfile>()?;
    client_module.add_class::<NewsletterFollower>()?;
    client_module.add_class::<NewsletterMessage>()?;
    client_module.add_class::<MemberLinkMode>()?;
    client_module.add_class::<MemberAddMode>()?;
    client_module.add_class::<MembershipApprovalMode>()?;
    client_module.add_class::<GroupParticipantOptions>()?;
    client_module.add_class::<CreateGroupOptions>()?;
    client_module.add_class::<CreateGroupResult>()?;
    client_module.add_class::<JoinGroupResult>()?;
    client_module.add_class::<ParticipantChangeResponse>()?;
    client_module.add_class::<MembershipRequest>()?;
    client_module.add_class::<GroupInfo>()?;
    client_module.add_class::<GroupOverview>()?;
    client_module.add_class::<StatusPrivacySetting>()?;
    client_module.add_class::<StatusSendOptions>()?;
    client_module.add_class::<ChatStateType>()?;
    client_module.add_class::<BlocklistEntry>()?;
    client_module.add_class::<PollOptionResult>()?;
    client_module.add_class::<PresenceStatus>()?;
    client_module.add_class::<PrivacyCategory>()?;
    client_module.add_class::<PrivacyValue>()?;
    client_module.add_class::<DisallowedListAction>()?;
    client_module.add_class::<PrivacySetting>()?;
    client_module.add_class::<DisallowedListUserEntry>()?;
    client_module.add_class::<DisallowedListUpdate>()?;
    client_module.add_class::<Tryx>()?;
    _py.add_submodule(&client_module)?;

    let events_module = PyModule::new(_py.py(), "events")?;
    events_module.add_class::<Dispatcher>()?;
    events_module.add_class::<EvConnected>()?;
    events_module.add_class::<EvDisconnected>()?;
    events_module.add_class::<EvLoggedOut>()?;
    events_module.add_class::<EvPairingQrCode>()?;
    events_module.add_class::<EvPairingCode>()?;
    events_module.add_class::<EvPairError>()?;
    events_module.add_class::<PairSuccessData>()?;
    events_module.add_class::<EvPairSuccess>()?;
    events_module.add_class::<EvQrScannedWithoutMultidevice>()?;
    events_module.add_class::<EvClientOutDated>()?;
    events_module.add_class::<EvStreamReplaced>()?;
    events_module.add_class::<TempBanReason>()?;
    events_module.add_class::<EvTemporaryData>()?;
    events_module.add_class::<EvTemporaryBan>()?;
    events_module.add_class::<EvConnectFailure>()?;
    events_module.add_class::<EvStreamError>()?;
    events_module.add_class::<ReceiptType>()?;
    events_module.add_class::<EvReceipt>()?;
    events_module.add_class::<UnavailableType>()?;
    events_module.add_class::<DecryptFailMode>()?;
    events_module.add_class::<EvUndecryptableMessage>()?;
    events_module.add_class::<MessageData>()?;
    events_module.add_class::<EvMessage>()?;
    events_module.add_class::<EvNotification>()?;
    events_module.add_class::<ChatPresence>()?;
    events_module.add_class::<ChatPresenceMedia>()?;
    events_module.add_class::<EvChatPresence>()?;
    events_module.add_class::<EvPresence>()?;
    events_module.add_class::<PictureUpdateData>()?;
    events_module.add_class::<EvPictureUpdate>()?;
    events_module.add_class::<UserAboutUpdateData>()?;
    events_module.add_class::<EvUserAboutUpdate>()?;
    events_module.add_class::<LazyConversation>()?;
    events_module.add_class::<EvJoinedGroup>()?;
    events_module.add_class::<EvGroupInfoUpdate>()?;
    events_module.add_class::<EvPushNameUpdateData>()?;
    events_module.add_class::<EvPushNameUpdate>()?;
    events_module.add_class::<EvSelfPushNameUpdated>()?;
    events_module.add_class::<PinUpdateData>()?;
    events_module.add_class::<EvPinUpdate>()?;
    events_module.add_class::<MuteUpdateData>()?;
    events_module.add_class::<EvMuteUpdate>()?;
    events_module.add_class::<MarkChatAsReadUpdateData>()?;
    events_module.add_class::<EvMarkChatAsReadUpdate>()?;
    events_module.add_class::<EvHistorySync>()?;
    events_module.add_class::<OfflineSyncData>()?;
    events_module.add_class::<EvOfflineSyncPreview>()?;
    events_module.add_class::<OfflineSyncCompletedData>()?;
    events_module.add_class::<EvOfflineSyncCompleted>()?;
    events_module.add_class::<DeviceListUpdateData>()?;
    events_module.add_class::<DeviceListUpdateType>()?;
    events_module.add_class::<DeviceNotificationInfo>()?;
    events_module.add_class::<EvDeviceListUpdate>()?;
    events_module.add_class::<BusinessStatusUpdateType>()?;
    events_module.add_class::<BusinessStatusUpdateData>()?;
    events_module.add_class::<EvBusinessStatusUpdate>()?;
    events_module.add_class::<EvArchiveUpdateData>()?;
    events_module.add_class::<EvArchiveUpdate>()?;
    events_module.add_class::<EvDisappearingModeChangedData>()?;
    events_module.add_class::<EvDisappearingModeChanged>()?;
    events_module.add_class::<EvContactNumberChangedData>()?;
    events_module.add_class::<EvContactNumberChanged>()?;
    events_module.add_class::<EvContactSyncRequestedData>()?;
    events_module.add_class::<EvContactSyncRequested>()?;
    events_module.add_class::<EvContactUpdatedData>()?;
    events_module.add_class::<EvContactUpdated>()?;
    events_module.add_class::<EvStarUpdateData>()?;
    events_module.add_class::<EvStarUpdate>()?;
    events_module.add_class::<EventGroupParticipant>()?;
    events_module.add_class::<GroupNotificationAction>()?;
    events_module.add_class::<GroupUpdateData>()?;
    events_module.add_class::<ContactUpdateData>()?;
    events_module.add_class::<EvGroupUpdate>()?;
    events_module.add_class::<DeleteMessageForMeUpdateData>()?;
    events_module.add_class::<EvDeleteMessageForMeUpdate>()?;
    events_module.add_class::<NewsletterLiveUpdateReaction>()?;
    events_module.add_class::<NewsletterUpdateMessage>()?;
    events_module.add_class::<NewsletterLiveUpdateData>()?;
    events_module.add_class::<EvNewsletterLiveUpdate>()?;
    events_module.add_class::<DeleteChatUpdateData>()?;
    events_module.add_class::<EvDeleteChatUpdate>()?;
    events_module.add_class::<EvContactUpdate>()?;
    events_module.add_class::<EvIdentityChange>()?;
    events_module.add_class::<IdentityChangeData>()?;
    events_module.add_class::<EvLockChatUpdate>()?;
    events_module.add_class::<LockChatUpdateData>()?;
    events_module.add_class::<EvFavoritesUpdate>()?;
    events_module.add_class::<FavoritesUpdateData>()?;
    events_module.add_class::<EvStatusPrivacyUpdate>()?;
    events_module.add_class::<StatusPrivacyUpdateData>()?;
    events_module.add_class::<EvUnarchiveChatsSettingUpdate>()?;
    events_module.add_class::<UnarchiveChatsSettingUpdateData>()?;
    events_module.add_class::<EvDisableLinkPreviewsUpdate>()?;
    events_module.add_class::<DisableLinkPreviewsUpdateData>()?;
    events_module.add_class::<EvContactRemoved>()?;
    events_module.add_class::<ContactRemovedData>()?;
    events_module.add_class::<EvOfflineSyncInterrupted>()?;
    events_module.add_class::<OfflineSyncInterruptedData>()?;
    events_module.add_class::<EvClientExpirationChanged>()?;
    events_module.add_class::<ClientExpirationChangedData>()?;
    events_module.add_class::<EvServerAck>()?;
    events_module.add_class::<ServerAckData>()?;
    events_module.add_class::<EvAppStateSyncFailed>()?;
    events_module.add_class::<AppStateSyncFailedData>()?;
    events_module.add_class::<EvMexNotification>()?;
    events_module.add_class::<MexNotificationData>()?;
    events_module.add_class::<EvFavoriteStickerUpdate>()?;
    events_module.add_class::<FavoriteStickerUpdateData>()?;
    events_module.add_class::<EvRemoveRecentStickerUpdate>()?;
    events_module.add_class::<RemoveRecentStickerUpdateData>()?;
    events_module.add_class::<EvCallLogSync>()?;
    events_module.add_class::<CallLogSyncData>()?;
    events_module.add_class::<EvReachoutTimelockUpdate>()?;
    events_module.add_class::<ReachoutTimelockUpdateData>()?;
    events_module.add_class::<EvMissedCall>()?;
    events_module.add_class::<MissedCallData>()?;
    events_module.add_class::<EvCallEndedElsewhere>()?;
    events_module.add_class::<CallEndedElsewhereData>()?;
    events_module.add_class::<EvCallLogHistory>()?;
    events_module.add_class::<CallLogHistoryData>()?;
    events_module.add_class::<EvPairingCodeRefresh>()?;
    events_module.add_class::<PairingCodeRefreshData>()?;
    events_module.add_class::<EvPairingCodeError>()?;
    events_module.add_class::<PairingCodeErrorData>()?;
    events_module.add_class::<EvPairingQrCodesExhausted>()?;
    events_module.add_class::<PairingQrCodesExhaustedData>()?;
    events_module.add_class::<EvQuickReplyUpdate>()?;
    events_module.add_class::<QuickReplyUpdateData>()?;
    events_module.add_class::<EvLabelEditUpdate>()?;
    events_module.add_class::<LabelEditUpdateData>()?;
    events_module.add_class::<EvLabelAssociationUpdate>()?;
    events_module.add_class::<LabelAssociationUpdateData>()?;
    events_module.add_class::<EvMessageLabelAssociationUpdate>()?;
    events_module.add_class::<MessageLabelAssociationUpdateData>()?;
    events_module.add_class::<EvClearChatUpdate>()?;
    events_module.add_class::<ClearChatUpdateData>()?;
    events_module.add_class::<EvUserStatusMuteUpdate>()?;
    events_module.add_class::<UserStatusMuteUpdateData>()?;
    events_module.add_class::<EvDirtyState>()?;
    events_module.add_class::<DirtyStateData>()?;
    events_module.add_class::<EvCompanionCodeRequest>()?;
    events_module.add_class::<CompanionCodeRequestData>()?;
    events_module.add_class::<EvFullHistorySyncOnDemandResponse>()?;
    events_module.add_class::<FullHistorySyncOnDemandResponseData>()?;
    events_module.add_class::<EvScheduledMessageRevealed>()?;
    events_module.add_class::<ScheduledMessageRevealedData>()?;
    events_module.add_class::<EvScheduledMessagePosted>()?;
    events_module.add_class::<ScheduledMessagePostedData>()?;
    events_module.add_class::<EvChatThemeUpdate>()?;
    events_module.add_class::<ChatThemeUpdateData>()?;
    events_module.add_class::<EvNoteEditUpdate>()?;
    events_module.add_class::<NoteEditUpdateData>()?;
    events_module.add_class::<EvDeviceAgentUpdate>()?;
    events_module.add_class::<DeviceAgentUpdateData>()?;
    events_module.add_class::<EvChatAssignmentUpdate>()?;
    events_module.add_class::<ChatAssignmentUpdateData>()?;
    events_module.add_class::<EvUsernameSet>()?;
    events_module.add_class::<UsernameSetData>()?;
    events_module.add_class::<EvUsernameDelete>()?;
    events_module.add_class::<UsernameDeleteData>()?;
    events_module.add_class::<EvOwnUsernameUpdate>()?;
    events_module.add_class::<OwnUsernameUpdateData>()?;
    events_module.add_class::<EvLabelSublistUpdate>()?;
    events_module.add_class::<LabelSublistUpdateData>()?;
    _py.add_submodule(&events_module)?;

    let backend_module = PyModule::new(_py.py(), "backend")?;
    backend_module.add_class::<BackendBase>()?;
    backend_module.add_class::<SqliteStore>()?;
    backend_module.add_class::<StoredDeviceSummary>()?;
    backend_module.add_class::<PyDevice>()?;
    backend_module.add_class::<PyLidPnMappingEntry>()?;
    backend_module.add_class::<PyDeviceListRecord>()?;
    backend_module.add_class::<PyTcTokenEntry>()?;
    backend_module.add_class::<PyAppStateSyncKey>()?;
    backend_module.add_class::<PyHashState>()?;
    backend_module.add_class::<PyAppStateMutationMAC>()?;
    backend_module.add_class::<PyMsgSecretEntry>()?;
    _py.add_submodule(&backend_module)?;

    let exceptions_module = PyModule::new(_py.py(), "exceptions")?;
    exceptions_module.add("FailedBuildClient", _py.py().get_type::<FailedBuildClient>())?;
    exceptions_module.add("FailedToDecodeProto", _py.py().get_type::<FailedToDecodeProto>())?;
    exceptions_module.add("EventDispatchError", _py.py().get_type::<EventDispatchError>())?;
    exceptions_module.add("PyPayloadBuildError", _py.py().get_type::<PyPayloadBuildError>())?;
    exceptions_module.add("UnsupportedBackend", _py.py().get_type::<UnsupportedBackend>())?;
    exceptions_module.add("UnsupportedEventType", _py.py().get_type::<UnsupportedEventType>())?;
    exceptions_module.add("ServerRejectionError", _py.py().get_type::<ServerRejectionError>())?;
    exceptions_module.add("TransportUnavailableError", _py.py().get_type::<TransportUnavailableError>())?;
    exceptions_module.add("HttpStatusError", _py.py().get_type::<HttpStatusError>())?;
    _py.add_submodule(&exceptions_module)?;

    let types_module = PyModule::new(_py.py(), "types")?;
    types_module.add_class::<JID>()?;
    types_module.add_class::<MessageSource>()?;
    types_module.add_class::<MsgBotInfo>()?;
    types_module.add_class::<MsgMetaInfo>()?;
    types_module.add_class::<MessageInfo>()?;
    types_module.add_class::<DeviceSentMeta>()?;
    types_module.add_class::<UploadResponse>()?;
    types_module.add_class::<ProfilePicture>()?;
    types_module.add_class::<SendResult>()?;
    types_module.add_class::<MediaReuploadResult>()?;
    types_module.add_class::<LidPnEntry>()?;
    _py.add_submodule(&types_module)?;
    let wacore_module = PyModule::new(_py.py(), "wacore")?;
    wacore_module.add_class::<NodeValue>()?;
    wacore_module.add_class::<NodeContent>()?;
    wacore_module.add_class::<Attrs>()?;
    wacore_module.add_class::<Node>()?;
    wacore_module.add_class::<KeyIndexInfo>()?;
    wacore_module.add_class::<BusinessSubscription>()?;
    wacore_module.add_class::<MediaType>()?;
    _py.add_submodule(&wacore_module)?;

    let helpers_module = PyModule::new(_py.py(), "helpers")?;
    helpers_module.add_class::<NewsletterHelpers>()?;
    helpers_module.add_class::<GroupsHelpers>()?;
    helpers_module.add_class::<StatusHelpers>()?;
    helpers_module.add_class::<ChatstateHelpers>()?;
    helpers_module.add_class::<BlockingHelpers>()?;
    helpers_module.add_class::<PollsHelpers>()?;
    helpers_module.add_class::<PresenceHelpers>()?;
    _py.add_submodule(&helpers_module)?;
    Ok(())
}

mod backend;
mod clients;
mod events;
mod types;
mod exceptions;
mod wacore;
mod log;
mod helpers;
