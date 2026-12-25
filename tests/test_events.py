"""Unit tests for Tryx event and client initialization."""

from __future__ import annotations

import tryx.events as events
from tryx.backend import SqliteStore
from tryx.client import Tryx


class TestEventClassesExist:
    """Verify that all expected event classes are importable."""

    EVENT_NAMES = [
        "EvConnected",
        "EvDisconnected",
        "EvLoggedOut",
        "EvPairSuccess",
        "EvPairError",
        "EvPairingQrCode",
        "EvPairingCode",
        "EvMessage",
        "EvReceipt",
        "EvUndecryptableMessage",
        "EvNotification",
        "EvChatPresence",
        "EvPresence",
        "EvPictureUpdate",
        "EvUserAboutUpdate",
        "EvJoinedGroup",
        "EvGroupInfoUpdate",
        "EvGroupUpdate",
        "EvContactUpdate",
        "EvPushNameUpdate",
        "EvSelfPushNameUpdated",
        "EvPinUpdate",
        "EvMuteUpdate",
        "EvArchiveUpdate",
        "EvMarkChatAsReadUpdate",
        "EvHistorySync",
        "EvOfflineSyncPreview",
        "EvOfflineSyncCompleted",
        "EvDeviceListUpdate",
        "EvBusinessStatusUpdate",
        "EvStreamReplaced",
        "EvTemporaryBan",
        "EvConnectFailure",
        "EvStreamError",
        "EvContactNumberChanged",
        "EvDisappearingModeChanged",
        "EvContactSyncRequested",
        "EvContactUpdated",
        "EvStarUpdate",
        "EvNewsletterLiveUpdate",
        "EvDeleteChatUpdate",
        "EvDeleteMessageForMeUpdate",
        "EvIdentityChange",
        "EvLockChatUpdate",
        "EvFavoritesUpdate",
        "EvStatusPrivacyUpdate",
        "EvUnarchiveChatsSettingUpdate",
        "EvDisableLinkPreviewsUpdate",
        "EvContactRemoved",
        "EvOfflineSyncInterrupted",
        "EvClientExpirationChanged",
        "EvServerAck",
        "EvAppStateSyncFailed",
        "EvMexNotification",
        "EvFavoriteStickerUpdate",
        "EvRemoveRecentStickerUpdate",
        "EvCallLogSync",
        "EvReachoutTimelockUpdate",
        "EvMissedCall",
        "EvCallEndedElsewhere",
        "EvCallLogHistory",
        "EvPairingCodeRefresh",
        "EvPairingCodeError",
        "EvPairingQrCodesExhausted",
        "EvQuickReplyUpdate",
        "EvLabelEditUpdate",
        "EvLabelAssociationUpdate",
        "EvMessageLabelAssociationUpdate",
        "EvClearChatUpdate",
        "EvUserStatusMuteUpdate",
        "EvDirtyState",
        "EvCompanionCodeRequest",
        "EvFullHistorySyncOnDemandResponse",
        "EvScheduledMessageRevealed",
        "EvScheduledMessagePosted",
        "EvChatThemeUpdate",
        "EvNoteEditUpdate",
        "EvDeviceAgentUpdate",
        "EvChatAssignmentUpdate",
        "EvUsernameSet",
        "EvUsernameDelete",
        "EvOwnUsernameUpdate",
        "EvLabelSublistUpdate",
    ]

    def test_all_event_classes_importable(self) -> None:
        for name in self.EVENT_NAMES:
            assert hasattr(events, name), f"Missing event class: {name}"
            cls = getattr(events, name)
            assert isinstance(cls, type), f"{name} is not a class"

    def test_lazy_client_events_have_data_property_and_data_classes(self) -> None:
        lazy_pairs = [
            ("EvIdentityChange", "IdentityChangeData"),
            ("EvLockChatUpdate", "LockChatUpdateData"),
            ("EvFavoritesUpdate", "FavoritesUpdateData"),
            ("EvStatusPrivacyUpdate", "StatusPrivacyUpdateData"),
            ("EvUnarchiveChatsSettingUpdate", "UnarchiveChatsSettingUpdateData"),
            ("EvDisableLinkPreviewsUpdate", "DisableLinkPreviewsUpdateData"),
            ("EvContactRemoved", "ContactRemovedData"),
            ("EvOfflineSyncInterrupted", "OfflineSyncInterruptedData"),
            ("EvClientExpirationChanged", "ClientExpirationChangedData"),
            ("EvServerAck", "ServerAckData"),
            ("EvAppStateSyncFailed", "AppStateSyncFailedData"),
            ("EvMexNotification", "MexNotificationData"),
            ("EvFavoriteStickerUpdate", "FavoriteStickerUpdateData"),
            ("EvRemoveRecentStickerUpdate", "RemoveRecentStickerUpdateData"),
            ("EvCallLogSync", "CallLogSyncData"),
            ("EvReachoutTimelockUpdate", "ReachoutTimelockUpdateData"),
            ("EvMissedCall", "MissedCallData"),
            ("EvCallEndedElsewhere", "CallEndedElsewhereData"),
            ("EvCallLogHistory", "CallLogHistoryData"),
            ("EvPairingCodeRefresh", "PairingCodeRefreshData"),
            ("EvPairingCodeError", "PairingCodeErrorData"),
            ("EvPairingQrCodesExhausted", "PairingQrCodesExhaustedData"),
            ("EvQuickReplyUpdate", "QuickReplyUpdateData"),
            ("EvLabelEditUpdate", "LabelEditUpdateData"),
            ("EvLabelAssociationUpdate", "LabelAssociationUpdateData"),
            ("EvMessageLabelAssociationUpdate", "MessageLabelAssociationUpdateData"),
            ("EvClearChatUpdate", "ClearChatUpdateData"),
            ("EvUserStatusMuteUpdate", "UserStatusMuteUpdateData"),
            ("EvDirtyState", "DirtyStateData"),
            ("EvCompanionCodeRequest", "CompanionCodeRequestData"),
            (
                "EvFullHistorySyncOnDemandResponse",
                "FullHistorySyncOnDemandResponseData",
            ),
            ("EvScheduledMessageRevealed", "ScheduledMessageRevealedData"),
            ("EvScheduledMessagePosted", "ScheduledMessagePostedData"),
            ("EvChatThemeUpdate", "ChatThemeUpdateData"),
            ("EvNoteEditUpdate", "NoteEditUpdateData"),
            ("EvDeviceAgentUpdate", "DeviceAgentUpdateData"),
            ("EvChatAssignmentUpdate", "ChatAssignmentUpdateData"),
            ("EvUsernameSet", "UsernameSetData"),
            ("EvUsernameDelete", "UsernameDeleteData"),
            ("EvOwnUsernameUpdate", "OwnUsernameUpdateData"),
            ("EvLabelSublistUpdate", "LabelSublistUpdateData"),
        ]
        for ev_name, data_name in lazy_pairs:
            ev_cls = getattr(events, ev_name)
            assert hasattr(ev_cls, "data"), f"{ev_name} missing .data property"
            assert hasattr(events, data_name), f"Missing data class: {data_name}"
            data_cls = getattr(events, data_name)
            assert isinstance(data_cls, type), f"{data_name} is not a class"


class TestTryxInitialization:
    """Verify that Tryx can be initialised with a SQLite backend."""

    def test_basic_init(self, tmp_path: object) -> None:
        import pathlib

        db = str(pathlib.Path(str(tmp_path)) / "test.db")
        backend = SqliteStore(db)
        app = Tryx(backend)
        client = app.get_client()
        assert client is not None
        assert not client.is_connected()

    def test_client_namespaces_exist(self, tmp_path: object) -> None:
        import pathlib

        db = str(pathlib.Path(str(tmp_path)) / "test2.db")
        backend = SqliteStore(db)
        app = Tryx(backend)
        client = app.get_client()
        for ns in [
            "contact",
            "chat_actions",
            "community",
            "newsletter",
            "groups",
            "status",
            "chatstate",
            "blocking",
            "polls",
            "presence",
            "privacy",
            "profile",
            "advanced",
            "labels",
            "comments",
            "events",
            "voip",
            "settings",
            "mex",
            "bots",
            "business",
        ]:
            assert hasattr(client, ns), f"Missing namespace: {ns}"

    def test_low_overhead_runtime_options_init(self, tmp_path: object) -> None:
        import pathlib

        db = str(pathlib.Path(str(tmp_path)) / "test_opts.db")
        backend = SqliteStore(db)
        app = Tryx(
            backend,
            signal_cache_max_entries=512,
            skip_history_sync=True,
            ab_props_fetch=False,
            presence_policy="manual",
            wanted_pre_key_count=100,
            resend_rate_limit=(10, 60),
        )
        client = app.get_client()
        assert hasattr(client.contact, "get_lid_pn_entry")
        assert hasattr(client, "download_reupload")
        assert hasattr(client.groups, "add_participants_with_history")
        assert hasattr(client.advanced, "set_skip_history_sync")
        assert hasattr(client.settings, "resync_app_state")
        assert hasattr(client.mex, "get_username")
        assert hasattr(client.bots, "list")
        assert hasattr(client.business, "get_catalog")

    def test_handler_registration(self, tmp_path: object) -> None:
        import pathlib

        db = str(pathlib.Path(str(tmp_path)) / "test3.db")
        backend = SqliteStore(db)
        app = Tryx(backend)

        @app.on(events.EvMessage)
        async def handler(client: object, event: object) -> None:
            pass

        assert handler is not None

    def test_stateless_decorator_composition_and_sync_api(
        self, tmp_path: object
    ) -> None:
        import pathlib

        db = str(pathlib.Path(str(tmp_path)) / "test4.db")
        backend = SqliteStore(db)
        app = Tryx(backend, signal_cache_max_entries=256)

        d_msg = app.on(events.EvMessage)
        d_conn = app.on(events.EvConnected)

        def on_msg(client: object, event: object) -> None:
            pass

        def on_conn(client: object, event: object) -> None:
            pass

        # Composing decorators out of order must register each to its own event
        d_msg(on_msg)
        d_conn(on_conn)

        client = app.get_client()
        for method in (
            "reply_text",
            "react",
            "download_media_to_file",
            "download_media",
        ):
            assert hasattr(client, method), f"Missing TryxClient.{method}"
        for method in (
            "wait_for_socket_ready",
            "wait_for_session_ready",
            "auto_reconnect_enabled",
            "set_auto_reconnect",
            "reconnect_immediately",
            "pair_with_code",
            "logout",
            "shutdown",
        ):
            assert hasattr(client.advanced, method), f"Missing AdvancedClient.{method}"
        assert hasattr(app, "shutdown")
        assert hasattr(client.polls, "create_quiz")

    def test_voip_call_handle_and_player_spawn_safety(self) -> None:
        from tryx.client import CallHandle
        from tryx.media import AudioPlayer, VideoPlayer

        for attr in (
            "phase",
            "media_connected",
            "is_answered",
            "hangup",
            "hangup_local",
        ):
            assert hasattr(CallHandle, attr), f"Missing CallHandle.{attr}"

        # Instantiating AudioPlayer / VideoPlayer outside an active Tokio task
        # must use pyo3-async-runtimes' managed runtime without panicking.
        audio_player = AudioPlayer()
        audio_player.stop()
        video_player = VideoPlayer(fps=15)
        video_player.stop()

    def test_ev_message_and_ev_receipt_lazy_properties_and_python_store_init(
        self,
    ) -> None:
        for attr in (
            "data",
            "id",
            "chat",
            "sender",
            "is_from_me",
            "is_group",
            "push_name",
            "timestamp",
            "text",
            "caption",
            "media_type",
            "has_media",
        ):
            assert hasattr(events.EvMessage, attr), f"Missing EvMessage.{attr}"

        for attr in ("source", "message_ids", "timestamp", "receipt_type"):
            assert hasattr(events.EvReceipt, attr), f"Missing EvReceipt.{attr}"

        class _DummyPythonStore:
            async def put_identity(self, *args: object, **kwargs: object) -> None:
                return None

        app = Tryx(_DummyPythonStore())  # type: ignore[arg-type]
        assert app.get_client() is not None
