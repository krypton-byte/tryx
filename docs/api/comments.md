# :material-comment-text: Comments Namespace (`client.comments`)

::: tryx.client.CommentsClient
    options:
      show_root_heading: true
      heading_level: 2

---

Send encrypted replies and reactions to announcement or thread comments.

## Usage Examples

```python
await client.comments.send_comment(
    chat_jid=group_jid,
    parent_msg_id=parent_id,
    text="Thanks for the update!",
)
```
