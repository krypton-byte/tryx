"""Tests for new features: multi-device SQLite store and new types."""

from __future__ import annotations

import asyncio
from pathlib import Path

from tryx.backend import SqliteStore, StoredDeviceSummary
from tryx.client import (
    ContactClient,
    GroupsClient,
    IsOnWhatsAppResult,
    UserInfo,
    UsernameLookupUser,
)


def test_sqlite_store_multidevice(tmp_path: Path) -> None:
    async def run() -> None:
        db_file = str(tmp_path / "devices.db")
        store = SqliteStore(db_file, 0)
        assert store.device_id == 0
        assert store.path == db_file

        dev_1 = await store.create_new_device()
        assert dev_1 > 0
        assert await store.device_exists(dev_1)

        devices = await store.list_devices()
        assert isinstance(devices, list)
        assert any(d.id == dev_1 for d in devices)
        for d in devices:
            assert isinstance(d, StoredDeviceSummary)
            assert isinstance(d.id, int)
            assert isinstance(d.push_name, str)
            assert isinstance(d.linked, bool)

        await store.remove_device(dev_1)
        assert not await store.device_exists(dev_1)

    asyncio.run(run())


def test_type_exports() -> None:
    assert hasattr(UsernameLookupUser, "__doc__")
    assert hasattr(IsOnWhatsAppResult, "__doc__")
    assert hasattr(UserInfo, "__doc__")
    assert hasattr(StoredDeviceSummary, "__doc__")
    assert hasattr(ContactClient, "find_by_username")
    assert hasattr(GroupsClient, "fetch_overviews")


def test_whatsapp_rust_0_9_alignment(tmp_path: Path) -> None:
    from tryx.backend import SqliteStore
    from tryx.client import (
        AssignmentsClient,
        BusinessAgentInfo,
        CallHandle,
        ChatActionsClient,
        ChatThemesClient,
        LabelsClient,
        ScheduledClient,
        ScheduledSendResult,
        Tryx,
        TryxClient,
    )
    from tryx.events import (
        EvChatAssignmentUpdate,
        EvChatThemeUpdate,
        EvCompanionCodeRequest,
        EvDeviceAgentUpdate,
        EvFullHistorySyncOnDemandResponse,
        EvNoteEditUpdate,
        EvOwnUsernameUpdate,
        EvScheduledMessagePosted,
        EvScheduledMessageRevealed,
        EvUsernameDelete,
        EvUsernameSet,
    )
    from tryx.exceptions import (
        HttpStatusError,
        ServerRejectionError,
        TransportUnavailableError,
    )

    assert issubclass(ServerRejectionError, RuntimeError)
    assert issubclass(TransportUnavailableError, RuntimeError)
    assert issubclass(HttpStatusError, RuntimeError)

    assert hasattr(TryxClient, "generate_link_preview")
    assert hasattr(CallHandle, "media_stats")
    assert hasattr(LabelsClient, "view")
    assert hasattr(LabelsClient, "view_all")
    assert hasattr(LabelsClient, "rebuild_if_uninitialized")
    assert hasattr(ChatActionsClient, "set_keep_chats_archived")
    assert hasattr(ChatActionsClient, "link_previews_disabled")
    assert hasattr(ChatActionsClient, "primary_link_preview_support")
    assert hasattr(ScheduledClient, "schedule_text")
    assert hasattr(ChatThemesClient, "set")
    assert hasattr(AssignmentsClient, "agents")
    assert hasattr(ScheduledSendResult, "__doc__")
    assert hasattr(BusinessAgentInfo, "__doc__")

    app = Tryx(
        SqliteStore(str(tmp_path / "aligned.db")),
        signal_cache_max_entries=128,
        ack_queue_limits=(64, 65536),
    )
    client = app.get_client()
    assert isinstance(client.scheduled, ScheduledClient)
    assert isinstance(client.chat_themes, ChatThemesClient)
    assert isinstance(client.assignments, AssignmentsClient)

    for ev_cls in (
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
    ):

        @app.on(ev_cls)
        async def _handler(_c: TryxClient, _e: object) -> None:
            pass

    class MinimalPythonStore:
        async def put_identity(self, address: str, key: bytes) -> None:
            pass

    py_app = Tryx(MinimalPythonStore())  # type: ignore[arg-type]
    assert py_app.get_client() is not None


def test_remaining_features_exposed(tmp_path: Path) -> None:
    from tryx.backend import SqliteStore
    from tryx.client import (
        AdvancedClient,
        AssignmentsClient,
        BotsClient,
        QuickRepliesClient,
        Tryx,
    )
    from tryx.events import EvLabelSublistUpdate

    assert hasattr(BotsClient, "hatch_profile")
    assert hasattr(AdvancedClient, "request_full_history_sync")
    assert hasattr(AdvancedClient, "fetch_message_history")
    assert hasattr(AdvancedClient, "request_syncd_snapshot_recovery")
    assert hasattr(AdvancedClient, "send_pdo_placeholder_resend_request")
    assert hasattr(AssignmentsClient, "read_persisted")
    assert hasattr(QuickRepliesClient, "set_quick_reply")
    assert hasattr(QuickRepliesClient, "delete_quick_reply")

    store = SqliteStore(str(tmp_path / "remaining.db"))
    app = Tryx(store)
    client = app.get_client()
    assert isinstance(client.quick_replies, QuickRepliesClient)

    @app.on(EvLabelSublistUpdate)
    async def _on_sublist(_c: object, _e: EvLabelSublistUpdate) -> None:
        pass

    async def _read() -> dict[str, object] | None:
        return await AssignmentsClient.read_persisted(store)

    persisted = asyncio.run(_read())
    assert persisted is None


def test_whatsapp_rust_upstream_sync_exposed() -> None:
    import pytest

    from tryx.client import (
        CallHandle,
        ChatActionsClient,
        CommunityClient,
        CommunitySubgroup,
        CreateGroupOptions,
        IncomingCallEvent,
        NewsletterClient,
        VoipClient,
    )
    from tryx.types import JID, MsgMetaInfo

    expected = {
        CommunityClient: [
            "leave",
            "set_allow_subgroup_suggestions",
            "join_subgroup_with_kind",
        ],
        NewsletterClient: ["get_admin_capabilities", "list_admin_capabilities"],
        ChatActionsClient: ["set_favorites"],
        VoipClient: ["voice_chat", "join_voice_chat"],
        CallHandle: [
            "send_reaction",
            "set_hand_raised",
            "wave_participant",
            "wave_all",
        ],
        IncomingCallEvent: ["is_voice_chat_announcement"],
        CommunitySubgroup: ["is_hidden_group", "creation", "owner"],
        MsgMetaInfo: ["reporting_validation_policy"],
    }
    for cls, names in expected.items():
        for name in names:
            assert hasattr(cls, name), f"{cls.__name__}.{name}"

    opts = CreateGroupOptions(
        "sub", parent=JID("123", "g.us"), hidden_group=True, description="d"
    )
    assert opts.parent is not None and opts.parent.user == "123"
    assert opts.hidden_group and opts.description == "d"
    with pytest.raises(TypeError):
        CreateGroupOptions("x", unknown=True)  # type: ignore[call-arg]
