use std::sync::Arc;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use whatsapp_rust::Client;
use whatsapp_rust::features::{
    BusinessProfileUpdate, CatalogOptions, CollectionOptions, CoverPhotoUpload, Product,
};

use crate::clients::require_client;
use crate::types::PyJidArg;

fn product_to_py_dict<'py>(py: Python<'py>, p: Product) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("id", p.id)?;
    d.set_item("retailer_id", p.retailer_id)?;
    d.set_item("name", p.name)?;
    d.set_item("description", p.description)?;
    d.set_item("url", p.url)?;
    d.set_item("shimmed_url", p.shimmed_url)?;
    d.set_item("is_hidden", p.is_hidden)?;
    d.set_item("is_sanctioned", p.is_sanctioned)?;
    d.set_item("max_available", p.max_available)?;
    d.set_item("availability", p.availability.map(|v| format!("{v:?}")))?;
    d.set_item("review_status", p.review_status)?;
    d.set_item("can_appeal", p.can_appeal)?;
    d.set_item("belongs_to", p.belongs_to)?;
    if let Some(price) = p.price {
        let pd = PyDict::new(py);
        pd.set_item("amount_1000", price.amount_1000)?;
        pd.set_item("currency", price.currency)?;
        d.set_item("price", pd)?;
    } else {
        d.set_item("price", py.None())?;
    }
    if let Some(sale) = p.sale_price {
        let sd = PyDict::new(py);
        sd.set_item("amount_1000", sale.price.amount_1000)?;
        sd.set_item("currency", sale.price.currency)?;
        sd.set_item("start_date", sale.start_date)?;
        sd.set_item("end_date", sale.end_date)?;
        d.set_item("sale_price", sd)?;
    } else {
        d.set_item("sale_price", py.None())?;
    }
    let images = p
        .images
        .into_iter()
        .map(|img| -> PyResult<Bound<'py, PyDict>> {
            let idict = PyDict::new(py);
            idict.set_item("id", img.id)?;
            idict.set_item("request_image_url", img.request_image_url)?;
            idict.set_item("original_image_url", img.original_image_url)?;
            Ok(idict)
        })
        .collect::<PyResult<Vec<_>>>()?;
    d.set_item("images", PyList::new(py, images)?)?;
    Ok(d)
}

#[inline]
fn validate_image_dimensions(
    image_width: Option<u32>,
    image_height: Option<u32>,
) -> PyResult<Option<(u32, u32)>> {
    match (image_width, image_height) {
        (Some(w), Some(h)) => Ok(Some((w, h))),
        (None, None) => Ok(None),
        _ => Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(
            "image_width and image_height must either both be provided or both be None",
        )),
    }
}

#[pyclass(frozen)]
pub struct BusinessClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

#[pymethods]
impl BusinessClient {
    #[pyo3(signature = (jid, limit=None, after=None, image_width=None, image_height=None, allow_shop_source=false, visitor_token=None))]
    #[allow(clippy::too_many_arguments)]
    fn get_catalog<'py>(
        &self,
        py: Python<'py>,
        jid: PyJidArg<'py>,
        limit: Option<u32>,
        after: Option<String>,
        image_width: Option<u32>,
        image_height: Option<u32>,
        allow_shop_source: bool,
        visitor_token: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let jid_value = jid.into_whatsapp_jid()?;
        let dims = validate_image_dimensions(image_width, image_height)?;
        let mut opts = CatalogOptions::default().with_allow_shop_source(allow_shop_source);
        if let Some(limit) = limit {
            opts = opts.with_limit(limit);
        }
        if let Some(after) = after {
            opts = opts.with_after(after);
        }
        if let Some((w, h)) = dims {
            opts = opts.with_image_dimensions(w, h);
        }
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let mut biz = client.business();
            if let Some(ref token) = visitor_token {
                biz = biz.with_catalog_visitor_token(token);
            }
            let cat = biz
                .get_catalog(&jid_value, &opts)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let d = PyDict::new(py);
                let products = cat
                    .products
                    .into_iter()
                    .map(|p| product_to_py_dict(py, p))
                    .collect::<PyResult<Vec<_>>>()?;
                d.set_item("products", PyList::new(py, products)?)?;
                d.set_item("after_cursor", cat.after_cursor)?;
                d.set_item("before_cursor", cat.before_cursor)?;
                Ok(d.unbind())
            })
        })
    }

    #[pyo3(signature = (jid, collection_limit=None, item_limit=None, after=None, image_width=None, image_height=None, visitor_token=None))]
    #[allow(clippy::too_many_arguments)]
    fn get_collections<'py>(
        &self,
        py: Python<'py>,
        jid: PyJidArg<'py>,
        collection_limit: Option<u32>,
        item_limit: Option<u32>,
        after: Option<String>,
        image_width: Option<u32>,
        image_height: Option<u32>,
        visitor_token: Option<String>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let jid_value = jid.into_whatsapp_jid()?;
        let dims = validate_image_dimensions(image_width, image_height)?;
        let mut opts = CollectionOptions::default();
        if let Some(limit) = collection_limit {
            opts = opts.with_collection_limit(limit);
        }
        if let Some(limit) = item_limit {
            opts = opts.with_item_limit(limit);
        }
        if let Some(after) = after {
            opts = opts.with_after(after);
        }
        if let Some((w, h)) = dims {
            opts = opts.with_image_dimensions(w, h);
        }
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let mut biz = client.business();
            if let Some(ref token) = visitor_token {
                biz = biz.with_catalog_visitor_token(token);
            }
            let res = biz
                .get_collections(&jid_value, &opts)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let d = PyDict::new(py);
                let cols = res
                    .collections
                    .into_iter()
                    .map(|c| -> PyResult<Bound<'_, PyDict>> {
                        let cd = PyDict::new(py);
                        cd.set_item("id", c.id)?;
                        cd.set_item("name", c.name)?;
                        let products = c
                            .products
                            .into_iter()
                            .map(|p| product_to_py_dict(py, p))
                            .collect::<PyResult<Vec<_>>>()?;
                        cd.set_item("products", PyList::new(py, products)?)?;
                        Ok(cd)
                    })
                    .collect::<PyResult<Vec<_>>>()?;
                d.set_item("collections", PyList::new(py, cols)?)?;
                d.set_item("after_cursor", res.after_cursor)?;
                Ok(d.unbind())
            })
        })
    }

    fn get_order<'py>(
        &self,
        py: Python<'py>,
        jid: PyJidArg<'py>,
        order_id: String,
        token: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let jid_value = jid.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Py<PyDict>>(py, locals, async move {
            let order = client
                .business()
                .get_order(&jid_value, &order_id, &token)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))?;
            Python::attach(|py| {
                let d = PyDict::new(py);
                d.set_item("creation_timestamp", order.creation_timestamp)?;
                let products = order
                    .products
                    .into_iter()
                    .map(|p| -> PyResult<Bound<'_, PyDict>> {
                        let pd = PyDict::new(py);
                        pd.set_item("id", p.id)?;
                        pd.set_item("name", p.name)?;
                        pd.set_item("quantity", p.quantity)?;
                        pd.set_item("price_1000", p.price.as_ref().map(|pr| pr.amount_1000))?;
                        pd.set_item("currency", p.price.and_then(|pr| pr.currency))?;
                        Ok(pd)
                    })
                    .collect::<PyResult<Vec<_>>>()?;
                d.set_item("products", PyList::new(py, products)?)?;
                if let Some(pd) = order.price_details {
                    let pdict = PyDict::new(py);
                    pdict.set_item("subtotal_1000", pd.subtotal.as_ref().map(|pr| pr.amount_1000))?;
                    pdict.set_item("total_1000", pd.total.as_ref().map(|pr| pr.amount_1000))?;
                    pdict.set_item("currency", pd.currency)?;
                    d.set_item("price_details", pdict)?;
                } else {
                    d.set_item("price_details", py.None())?;
                }
                Ok(d.unbind())
            })
        })
    }

    #[pyo3(signature = (description=None, address=None, latitude=None, longitude=None, email=None, websites=None, categories=None))]
    #[allow(clippy::too_many_arguments)]
    fn update_profile<'py>(
        &self,
        py: Python<'py>,
        description: Option<String>,
        address: Option<String>,
        latitude: Option<f64>,
        longitude: Option<f64>,
        email: Option<String>,
        websites: Option<Vec<String>>,
        categories: Option<Vec<String>>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let update = BusinessProfileUpdate {
            address,
            latitude,
            longitude,
            description,
            email,
            websites,
            categories,
            business_hours: None,
        };
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .business()
                .update_profile(&update)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    fn set_cover_photo<'py>(
        &self,
        py: Python<'py>,
        id: String,
        token: String,
        timestamp: i64,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .business()
                .set_cover_photo(CoverPhotoUpload {
                    id,
                    token,
                    timestamp,
                })
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    fn remove_cover_photo<'py>(&self, py: Python<'py>, id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .business()
                .remove_cover_photo(&id)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    #[pyo3(signature = (id, shortcut, message, keywords=vec![], count=0))]
    fn set_quick_reply<'py>(
        &self,
        py: Python<'py>,
        id: String,
        shortcut: String,
        message: String,
        keywords: Vec<String>,
        count: i32,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .quick_replies()
                .set_quick_reply(&id, &shortcut, &message, keywords, count)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }

    fn delete_quick_reply<'py>(
        &self,
        py: Python<'py>,
        id: String,
    ) -> PyResult<Bound<'py, PyAny>> {
        let client = require_client(&self.client_rx)?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .quick_replies()
                .delete_quick_reply(&id)
                .await
                .map_err(|e| PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(e.to_string()))
        })
    }
}
