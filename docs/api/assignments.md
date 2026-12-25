# :material-account-switch: Assignments Namespace (`client.assignments`)

::: tryx.client.AssignmentsClient
    options:
      show_root_heading: true
      heading_level: 2

::: tryx.client.BusinessAgentInfo
    options:
      show_root_heading: true
      heading_level: 2

---

Manage WhatsApp Business multi-agent chat assignments, check collection readiness, and read persisted agent directories offline without starting a live client.

## Usage Examples

```python
from tryx.backend import SqliteStore
from tryx.client import AssignmentsClient

# Live client operations
agents = await client.assignments.agents()
await client.assignments.assign_chat(chat_jid, agents[0].id)
await client.assignments.unassign_chat(chat_jid)

# Offline read without a running Tryx client
persisted = await AssignmentsClient.read_persisted(SqliteStore("whatsapp.db"))
```
