# :material-tune: Advanced Namespace (`client.advanced`)

::: tryx.client.AdvancedClient
    options:
      show_root_heading: true
      heading_level: 2

---

Low-level connection diagnostics, lifecycle waiters, runtime configuration toggles, pairing-code flow, and Peer Data Operation (PDO) history recovery.

## Usage Examples

```python
# Wait for initial socket & session readiness
await client.advanced.wait_for_socket_ready(10.0)
await client.advanced.wait_for_session_ready(15.0)

# Request on-demand full history sync or message history
req_id = await client.advanced.request_full_history_sync(history_duration_days=90)
history_req = await client.advanced.fetch_message_history(
    chat_jid=chat_jid,
    oldest_msg_id=msg_id,
    oldest_msg_from_me=False,
    oldest_msg_timestamp_ms=ts_ms,
    count=50,
)
```
