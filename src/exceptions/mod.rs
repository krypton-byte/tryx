mod exceptions;

pub use exceptions::{
	EventDispatchError,
	FailedBuildClient,
	FailedToDecodeProto,
	HttpStatusError,
	PyPayloadBuildError,
	ServerRejectionError,
	TransportUnavailableError,
	UnsupportedBackend,
	UnsupportedEventType,
	map_wa_error,
};
