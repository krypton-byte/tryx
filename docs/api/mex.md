# :material-graphql: MEX Namespace (`client.mex`)

::: tryx.client.MexClient
    options:
      show_root_heading: true
      heading_level: 2

---

Execute WhatsApp MEX (GraphQL) queries and manage own username handles.

## Usage Examples

```python
own = await client.mex.get_username()
print("Username info:", own)
```
