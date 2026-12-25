# :material-calendar-clock: Scheduled Namespace (`client.scheduled`)

::: tryx.client.ScheduledClient
    options:
      show_root_heading: true
      heading_level: 2

::: tryx.client.ScheduledSendResult
    options:
      show_root_heading: true
      heading_level: 2

---

Prepare, publish, and cancel scheduled WhatsApp messages. Listen to `EvScheduledMessageRevealed` and `EvScheduledMessagePosted` for lifecycle notifications.

## Usage Examples

```python
import time

send_at = int(time.time()) + 3600
res = await client.scheduled.schedule_text(chat_jid, "Reminder!", send_at)
print("Scheduled:", res.message_id, "reveal_key_id:", res.reveal_key_id)

# Cancel before reveal
await client.scheduled.unschedule(chat_jid, res.message_id, res.reveal_key_id)
```
