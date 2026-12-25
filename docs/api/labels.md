# :material-label: Labels Namespace (`client.labels`)

::: tryx.client.LabelsClient
    options:
      show_root_heading: true
      heading_level: 2

---

Manage WhatsApp Business labels, chat label associations, and label recovery from app-state sync.

## Usage Examples

```python
# Create and attach a label
await client.labels.create_label("L1", "VIP", 0x00A884)
await client.labels.add_chat_label(chat_jid, "L1")

# Read persisted labels view or rebuild if uninitialized
labels_json = await client.labels.view()
all_labels_json = await client.labels.view_all()
status = await client.labels.rebuild_if_uninitialized()
```
