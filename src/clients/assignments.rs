use std::sync::Arc;

use pyo3::{Bound, Py, PyAny, PyErr, PyResult, Python, pyclass, pymethods, types::PyDictMethods};
use pyo3_async_runtimes::tokio::{future_into_py_with_locals, get_current_locals};
use tokio::sync::watch;
use wacore::types::events::BusinessAgent;
use whatsapp_rust::Client;
use whatsapp_rust::features::ChatAssignmentsReadiness;

use crate::exceptions::map_wa_error;
use crate::types::{JID, PyJidArg};

#[pyclass(skip_from_py_object)]
#[derive(Clone)]
pub struct BusinessAgentInfo {
    #[pyo3(get)]
    pub id: String,
    #[pyo3(get)]
    pub name: String,
    #[pyo3(get)]
    pub device_id: Option<i32>,
    #[pyo3(get)]
    pub deleted: bool,
    #[pyo3(get)]
    pub is_me: bool,
}

impl From<BusinessAgent> for BusinessAgentInfo {
    fn from(agent: BusinessAgent) -> Self {
        Self {
            id: agent.id,
            name: agent.name,
            device_id: agent.device_id,
            deleted: agent.deleted,
            is_me: agent.is_me,
        }
    }
}

#[pyclass]
pub struct AssignmentsClient {
    pub client_rx: watch::Receiver<Option<Arc<Client>>>,
}

impl AssignmentsClient {
    fn get_client(&self) -> PyResult<Arc<Client>> {
        self.client_rx.borrow().clone().ok_or_else(|| {
            PyErr::new::<pyo3::exceptions::PyRuntimeError, _>(
                "Client is not running. Call Tryx.run() or Tryx.run_blocking() first.",
            )
        })
    }
}

#[pymethods]
impl AssignmentsClient {
    fn readiness<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, String>(py, locals, async move {
            let status = client
                .chat_assignments()
                .readiness()
                .await
                .map_err(map_wa_error)?;
            Ok(match status {
                ChatAssignmentsReadiness::Complete => "complete".to_string(),
                ChatAssignmentsReadiness::Incomplete => "incomplete".to_string(),
            })
        })
    }

    fn agents<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Vec<Py<BusinessAgentInfo>>>(py, locals, async move {
            let agents = client
                .chat_assignments()
                .agents()
                .await
                .map_err(map_wa_error)?;
            Python::attach(|py| {
                agents
                    .into_iter()
                    .map(|a| Py::new(py, BusinessAgentInfo::from(a)))
                    .collect()
            })
        })
    }

    fn agents_if_complete<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Option<Vec<Py<BusinessAgentInfo>>>>(py, locals, async move {
            let agents = client
                .chat_assignments()
                .agents_if_complete()
                .await
                .map_err(map_wa_error)?;
            match agents {
                Some(list) => Python::attach(|py| {
                    list.into_iter()
                        .map(|a| Py::new(py, BusinessAgentInfo::from(a)))
                        .collect::<PyResult<Vec<_>>>()
                        .map(Some)
                }),
                None => Ok(None),
            }
        })
    }

    fn assigned_agent<'py>(&self, py: Python<'py>, jid: PyJidArg<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let jid_value = jid.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Option<Py<BusinessAgentInfo>>>(py, locals, async move {
            let agent = client
                .chat_assignments()
                .assigned_agent(&jid_value)
                .await
                .map_err(map_wa_error)?;
            match agent {
                Some(a) => Python::attach(|py| Py::new(py, BusinessAgentInfo::from(a)).map(Some)),
                None => Ok(None),
            }
        })
    }

    fn assigned_chats<'py>(&self, py: Python<'py>, agent_id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Vec<Py<JID>>>(py, locals, async move {
            let chats = client
                .chat_assignments()
                .assigned_chats(agent_id.as_str())
                .await
                .map_err(map_wa_error)?;
            Python::attach(|py| chats.into_iter().map(|j| Py::new(py, JID::from(j))).collect())
        })
    }

    fn assign_chat<'py>(&self, py: Python<'py>, jid: PyJidArg<'py>, agent_id: String) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let jid_value = jid.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .chat_assignments()
                .assign_chat(&jid_value, agent_id.as_str())
                .await
                .map_err(map_wa_error)?;
            Ok(())
        })
    }

    fn unassign_chat<'py>(&self, py: Python<'py>, jid: PyJidArg<'py>) -> PyResult<Bound<'py, PyAny>> {
        let client = self.get_client()?;
        let jid_value = jid.into_whatsapp_jid()?;
        let locals = get_current_locals(py)?;
        future_into_py_with_locals(py, locals, async move {
            client
                .chat_assignments()
                .unassign_chat(&jid_value)
                .await
                .map_err(map_wa_error)?;
            Ok(())
        })
    }

    #[staticmethod]
    fn read_persisted<'py>(
        py: Python<'py>,
        store: Py<crate::backend::SqliteStore>,
    ) -> PyResult<Bound<'py, PyAny>> {
        let fut = store.borrow(py).connect_future();
        let locals = get_current_locals(py)?;
        future_into_py_with_locals::<_, Option<Py<pyo3::types::PyDict>>>(py, locals, async move {
            let inner = fut
                .await
                .map_err(PyErr::new::<pyo3::exceptions::PyRuntimeError, _>)?;
            let persisted = whatsapp_rust::features::ChatAssignmentsView::read_persisted(&inner)
                .await
                .map_err(map_wa_error)?;
            let Some(data) = persisted else {
                return Ok(None);
            };
            Python::attach(|py| {
                let dict = pyo3::types::PyDict::new(py);
                let agents = data
                    .agents
                    .into_iter()
                    .map(|a| Py::new(py, BusinessAgentInfo::from(a)))
                    .collect::<PyResult<Vec<_>>>()?;
                let mut assignments = Vec::with_capacity(data.assignments.len());
                for item in data.assignments {
                    let row = pyo3::types::PyDict::new(py);
                    row.set_item("chat_jid", Py::new(py, JID::from(item.chat_jid))?)?;
                    row.set_item("agent_id", item.agent_id)?;
                    row.set_item("sequence", item.sequence)?;
                    assignments.push(row);
                }
                dict.set_item("agents", pyo3::types::PyList::new(py, agents)?)?;
                dict.set_item("assignments", pyo3::types::PyList::new(py, assignments)?)?;
                Ok(Some(dict.unbind()))
            })
        })
    }
}
