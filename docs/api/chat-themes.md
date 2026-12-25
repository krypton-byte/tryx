# :material-palette: Chat Themes Namespace (`client.chat_themes`)

::: tryx.client.ChatThemesClient
    options:
      show_root_heading: true
      heading_level: 2

---

Set, clear, or upload custom wallpaper images for shared chat themes. Incoming changes emit `EvChatThemeUpdate`.

## Usage Examples

```python
await client.chat_themes.set(chat_jid, color_scheme_id="1")

with open("wallpaper.jpg", "rb") as f:
    await client.chat_themes.set_custom_image(
        chat_jid, f.read(), color_scheme_id="1", dim_level=0.3
    )

await client.chat_themes.clear(chat_jid)
```
