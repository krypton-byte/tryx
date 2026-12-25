"""Typed exception hierarchy for Tryx."""

class FailedBuildClient(Exception):
    """Raised when the automation client cannot be initialized."""

class FailedToDecodeProto(Exception):
    """Raised when protobuf payload decoding fails."""

class EventDispatchError(Exception):
    """Raised when event callback dispatching fails."""

class PyPayloadBuildError(Exception):
    """Raised when Python payload conversion into Rust structures fails."""

class UnsupportedBackend(Exception):
    """Raised when a backend object is not supported by the current runtime."""

class UnsupportedEventType(Exception):
    """Raised when registering or dispatching an unknown event class."""

class ServerRejectionError(RuntimeError):
    """Raised when the WhatsApp server rejects a request."""

class TransportUnavailableError(RuntimeError):
    """Raised when the transport is offline or unavailable."""

class HttpStatusError(RuntimeError):
    """Raised when an HTTP/CDN request fails with a non-success status."""

# Backward-compatible aliases.
class BuildBotError(FailedBuildClient):
    """Backward-compatible alias of FailedBuildClient."""

class UnsupportedEventTypeError(UnsupportedEventType):
    """Backward-compatible alias of UnsupportedEventType."""

class UnsupportedBackendError(UnsupportedBackend):
    """Backward-compatible alias of UnsupportedBackend."""

class FailedBuildBot(FailedBuildClient):
    """Backward-compatible alias of FailedBuildClient."""
