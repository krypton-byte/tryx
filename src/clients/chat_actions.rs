use std::sync::Arc;

use waproto::protobuf::{Message, MessageField};
use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use waproto::whatsapp as wa;
use whatsapp_rust::Client;
use whatsapp_rust::{RevokeType, SyncActionMessageRange, message_range};

use crate::events::proto_cache::{
    parse_proto_bytes,
    proto_message_key,
    proto_sync_action_message_range,
};
use crate::types::JID;

#[pyclass]
pub struct ChatActionsClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl ChatActionsClient {
    fn decode_sync_action_message_range(
        py: Python<'_>,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Option<SyncActionMessageRange>> {
        match message_range {
            Some(range) => {
                let serialized: Vec<u8> =
                    range.call_method0(py, "SerializeToString")?.extract(py)?;
                let parsed = SyncActionMessageRange::decode(&mut serialized.as_slice()).map_err(|e| {
                    PyErr::new::<pyo3::exceptions::PyValueError, _>(
                        format!("Failed to decode SyncActionMessageRange: {}", e),
                    )
                })?;
                Ok(Some(parsed))
            }
            None => Ok(None),
        }
    }

    fn decode_message_key(py: Python<'_>, key: Py<PyAny>) -> PyResult<wa::MessageKey> {
        let serialized: Vec<u8> = key.call_method0(py, "SerializeToString")?.extract(py)?;
        wa::MessageKey::decode(&mut serialized.as_slice()).map_err(|e| {
            PyErr::new::<pyo3::exceptions::PyValueError, _>(
                format!("Failed to decode MessageKey: {}", e),
            )
        })
    }

    fn encode_message_key(py: Python<'_>, key: wa::MessageKey) -> PyResult<Py<PyAny>> {
        let bytes = key.encode_to_vec();
        parse_proto_bytes(py, proto_message_key(py)?, bytes.as_slice())
    }

    fn encode_sync_action_message_range(
        py: Python<'_>,
        range: SyncActionMessageRange,
    ) -> PyResult<Py<PyAny>> {
        let bytes = range.encode_to_vec();
        parse_proto_bytes(py, proto_sync_action_message_range(py)?, bytes.as_slice())
    }
}

#[pymethods]
impl ChatActionsClient {
    #[staticmethod]
    fn build_message_key<'py>(
        py: Python<'py>,
        id: String,
        remote_jid: Py<JID>,
        from_me: bool,
        participant: Option<Py<JID>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let remote = remote_jid.bind(py).borrow().as_whatsapp_jid();
        let participant_jid = participant
            .as_ref()
            .map(|p| p.bind(py).borrow().as_whatsapp_jid());
        let mut key = wa::MessageKey::default();
        key.remote_jid = Some(remote.to_string());
        key.id = Some(id);
        key.from_me = Some(from_me);
        key.participant = participant_jid.map(|p| p.to_string());
        Ok(Self::encode_message_key(py, key)?.into_bound(py).into_any())
    }

    #[staticmethod]
    fn build_message_range<'py>(
        py: Python<'py>,
        last_message_timestamp: i64,
        last_system_message_timestamp: Option<i64>,
        messages: Vec<(Py<PyAny>, i64)>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let mut owned = Vec::with_capacity(messages.len());
        for (key, ts) in messages {
            let parsed = Self::decode_message_key(py, key)?;
            let remote_str = parsed.remote_jid.as_deref().unwrap_or("");
            let chat: whatsapp_rust::Jid = remote_str.parse().map_err(|e| {
                PyErr::new::<pyo3::exceptions::PyValueError, _>(format!("Invalid remote_jid: {e}"))
            })?;
            let id = whatsapp_rust::MessageId::new(parsed.id.as_deref().unwrap_or(""))
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
            let from_me = parsed.from_me.unwrap_or(false);
            let participant = parsed
                .participant
                .as_deref()
                .map(|s| s.parse::<whatsapp_rust::Jid>())
                .transpose()
                .map_err(|e| {
                    PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
                        "Invalid participant: {e}"
                    ))
                })?;
            owned.push((chat, id, from_me, participant, ts));
        }
        let mut refs = Vec::with_capacity(owned.len());
        for (chat, id, from_me, participant, ts) in &owned {
            let mref = whatsapp_rust::MessageRef::new(chat, id.clone(), participant.as_ref(), *from_me)
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
            refs.push((mref, *ts));
        }
        let range = message_range(
            last_message_timestamp,
            last_system_message_timestamp,
            refs,
        );
        Ok(Self::encode_sync_action_message_range(py, range)?
            .into_bound(py)
            .into_any())
    }

    fn archive_chat<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .archive_chat(&jid_value, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn unarchive_chat<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .unarchive_chat(&jid_value, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (jid, message_range = None))]
    fn pin_chat<'py>(&self, py: Python<'py>, jid: Py<JID>, message_range: Option<Py<PyAny>>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .pin_chat_with_range(&jid_value, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn unpin_chat<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .unpin_chat(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    /// Replace favorite chats in display order; an empty list clears them.
    fn set_favorites<'py>(&self, py: Python<'py>, chats: Vec<Py<JID>>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chats: Vec<_> = chats.iter().map(|j| j.bind(py).borrow().as_whatsapp_jid()).collect();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client.chat_actions().set_favorites(&chats).await.map_err(crate::exceptions::map_wa_error)
        })
    }

    fn mute_chat<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .mute_chat(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn mute_chat_until<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        mute_end_timestamp_ms: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .mute_chat_until(&jid_value, mute_end_timestamp_ms)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn unmute_chat<'py>(&self, py: Python<'py>, jid: Py<JID>) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .unmute_chat(&jid_value)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn star_message<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        participant_jid: Option<Py<JID>>,
        message_id: String,
        from_me: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let participant_jid_value = participant_jid
            .as_ref()
            .map(|p| p.bind(py).borrow().as_whatsapp_jid());
        let msg_id = whatsapp_rust::MessageId::new(&message_id)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            let target = whatsapp_rust::MessageRef::new(
                &chat_jid_value,
                msg_id,
                participant_jid_value.as_ref(),
                from_me,
            )
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
            client
                .chat_actions()
                .star_message(&target)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn unstar_message<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        participant_jid: Option<Py<JID>>,
        message_id: String,
        from_me: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let participant_jid_value = participant_jid
            .as_ref()
            .map(|p| p.bind(py).borrow().as_whatsapp_jid());
        let msg_id = whatsapp_rust::MessageId::new(&message_id)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            let target = whatsapp_rust::MessageRef::new(
                &chat_jid_value,
                msg_id,
                participant_jid_value.as_ref(),
                from_me,
            )
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
            client
                .chat_actions()
                .unstar_message(&target)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn mark_chat_as_read<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        read: bool,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .mark_chat_as_read(&jid_value, read, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn delete_chat<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        delete_media: bool,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .delete_chat(&jid_value, delete_media, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn delete_message_for_me<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        participant_jid: Option<Py<JID>>,
        message_id: String,
        from_me: bool,
        delete_media: bool,
        message_timestamp: Option<i64>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let participant_jid_value = participant_jid
            .as_ref()
            .map(|p| p.bind(py).borrow().as_whatsapp_jid());
        let msg_id = whatsapp_rust::MessageId::new(&message_id)
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            let target = whatsapp_rust::MessageRef::new(
                &chat_jid_value,
                msg_id,
                participant_jid_value.as_ref(),
                from_me,
            )
            .map_err(|e| PyErr::new::<pyo3::exceptions::PyValueError, _>(e.to_string()))?;
            client
                .chat_actions()
                .delete_message_for_me(&target, delete_media, message_timestamp)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (jid, delete_starred, delete_media, message_range=None))]
    fn clear_chat<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        delete_starred: bool,
        delete_media: bool,
        message_range: Option<Py<PyAny>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let parsed_range = Self::decode_sync_action_message_range(py, message_range)?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            let mut opts = whatsapp_rust::ClearChatOptions::default();
            opts.starred_messages = if delete_starred {
                whatsapp_rust::StarredMessages::Delete
            } else {
                whatsapp_rust::StarredMessages::Keep
            };
            opts.media = if delete_media {
                whatsapp_rust::MediaDeletion::Delete
            } else {
                whatsapp_rust::MediaDeletion::Keep
            };
            client
                .chat_actions()
                .clear_chat_with_options(&jid_value, opts, parsed_range)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (jid, full_name=None, first_name=None, save_on_primary_addressbook=false))]
    fn save_contact<'py>(
        &self,
        py: Python<'py>,
        jid: Py<JID>,
        full_name: Option<String>,
        first_name: Option<String>,
        save_on_primary_addressbook: bool,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let jid_value = jid.bind(py).borrow().as_whatsapp_jid();
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .chat_actions()
                .save_contact(&jid_value, full_name, first_name, save_on_primary_addressbook)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn edit_message<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        original_id: String,
        new_message: Py<PyAny>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let message_value: wa::Message = crate::events::proto_cache::decode_py_proto(py, &new_message)?;
        let locals = get_current_locals(py)?;

        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .edit_message_raw(
                    chat_jid_value,
                    original_id,
                    message_value,
                    whatsapp_rust::EditOptions::default(),
                )
                .await
                .map(|result| result.message_id.into_string())
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    #[pyo3(signature = (chat_jid, message_id, original_sender=None))]
    fn revoke_message<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        message_id: String,
        original_sender: Option<Py<JID>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let revoke_type = original_sender
            .as_ref()
            .map(|jid| RevokeType::Admin {
                original_sender: jid.bind(py).borrow().as_whatsapp_jid(),
            })
            .unwrap_or(RevokeType::Sender);
        let locals = get_current_locals(py)?;

        future_into_py_with_locals(py, locals, async move {
            client
                .revoke_message_raw(chat_jid_value, message_id, revoke_type)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    #[pyo3(signature = (chat_jid, message_id, reaction, from_me=false, participant_jid=None))]
    fn react_message<'py>(
        &self,
        py: Python<'py>,
        chat_jid: Py<JID>,
        message_id: String,
        reaction: String,
        from_me: bool,
        participant_jid: Option<Py<JID>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let chat_jid_value = chat_jid.bind(py).borrow().as_whatsapp_jid();
        let participant = participant_jid
            .as_ref()
            .map(|jid| jid.bind(py).borrow().as_whatsapp_jid().to_string());
        let mut key = wa::MessageKey::default();
        key.remote_jid = Some(chat_jid_value.to_string());
        key.id = Some(message_id);
        key.from_me = Some(from_me);
        key.participant = participant;
        let mut react = wa::message::ReactionMessage::default();
        react.key = MessageField::some(key);
        react.text = Some(reaction);
        react.sender_timestamp_ms = Some(wacore::time::now_millis());
        let mut reaction_message = wa::Message::default();
        reaction_message.reaction_message = MessageField::some(react);
        let locals = get_current_locals(py)?;

        future_into_py_with_locals::<_, String>(py, locals, async move {
            client
                .send_message(chat_jid_value, reaction_message)
                .await
                .map(|result| result.message_id.into_string())
                .map_err(crate::exceptions::map_wa_error)
        })
    }

    fn set_keep_chats_archived<'py>(&self, py: Python<'py>, keep: bool) -> PyResult<Bound<'py, PyAny>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .app_state_settings()
                .set_keep_chats_archived(keep)
                .await
                .map_err(crate::exceptions::map_wa_error)?;
            Ok(())
        })
    }

    fn link_previews_disabled(&self) -> PyResult<Option<bool>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        Ok(client.app_state_settings().link_previews_disabled())
    }

    fn primary_link_preview_support(&self) -> PyResult<Option<(bool, bool)>> {
        let client = crate::clients::require_client(&self.client_rx)?;
        Ok(client.primary_link_preview_support())
    }
}
