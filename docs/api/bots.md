# :material-robot: Bots Namespace (`client.bots`)

::: tryx.client.BotsClient
    options:
      show_root_heading: true
      heading_level: 2

---

Discover first-party AI bots and read Muse / Hatch integration bot profiles.

## Usage Examples

```python
directory = await client.bots.list()
hatch = await client.bots.hatch_profile()
```
