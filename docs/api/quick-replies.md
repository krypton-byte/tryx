# :material-lightning-bolt: Quick Replies Namespace (`client.quick_replies`)

::: tryx.client.QuickRepliesClient
    options:
      show_root_heading: true
      heading_level: 2

---

Create, update, and delete WhatsApp Business quick replies synced through app-state.

## Usage Examples

```python
await client.quick_replies.set_quick_reply(
    id="qr-1",
    shortcut="/hello",
    message="Hi! How can we help today?",
    keywords=["hi", "hello"],
)
await client.quick_replies.delete_quick_reply("qr-1")
```
