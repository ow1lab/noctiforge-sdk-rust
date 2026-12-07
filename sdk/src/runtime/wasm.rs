use prost::Message;

use noctiforge_protocol::invocation::{InvokeRequest, InvokeResponse, Problem, invoke_response};
use serde::{Serialize, de::DeserializeOwned};

/// Allocate guest memory for a host-written request.
///
/// The host owns the pointer until `run(ptr, len)` consumes it. A zero-length
/// buffer is represented by a null pointer.
#[must_use]
pub extern "C" fn alloc(len: u32) -> u32 {
    if len == 0 {
        return 0;
    }
    let buffer = vec![0_u8; usize::try_from(len).unwrap_or_default()].into_boxed_slice();
    u32::try_from(Box::into_raw(buffer).cast::<u8>().addr()).unwrap_or_default()
}

/// Free a buffer after the host has copied it.
///
/// This can also cancel an allocated request before `run`. Only pointers from
/// `alloc` or `run` may be freed, once, with their original length.
///
/// # Safety
/// `ptr` and `len` must describe a live buffer returned by this module, or
/// `(0, 0)`. Never pass a foreign pointer or a different length.
pub unsafe extern "C" fn dealloc(ptr: u32, len: u32) {
    if len == 0 {
        return;
    }
    // SAFETY: The caller guarantees the pointer and length match a live boxed slice.
    unsafe {
        drop(Box::from_raw(core::ptr::slice_from_raw_parts_mut(
            core::ptr::with_exposed_provenance_mut::<u8>(usize::try_from(ptr).unwrap_or_default()),
            usize::try_from(len).unwrap_or_default(),
        )));
    };
}

/// Consume an allocated request and return a packed response.
///
/// The high 32 bits are the response pointer and the low 32 bits its length.
/// The host must call `dealloc` after reading it. Invalid requests are freed.
///
/// # Safety
/// `ptr` and `len` must identify a live buffer returned by `alloc`, or `(0, 0)`.
pub unsafe fn execute<F, Fut, Req, Res>(handler: F, ptr: u32, len: u32) -> u64
where
    F: FnOnce(Req, noctiforge_protocol::invocation::Context) -> Fut,
    Fut: Future<Output = Result<Res, Problem>>,
    Req: DeserializeOwned,
    Res: Serialize,
{
    let input = if len == 0 {
        Vec::new()
    } else {
        // SAFETY: The host provides an allocation from `alloc` with exactly this length.
        unsafe {
            Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                core::ptr::with_exposed_provenance_mut::<u8>(
                    usize::try_from(ptr).unwrap_or_default(),
                ),
                usize::try_from(len).unwrap_or_default(),
            ))
        }
        .into_vec()
    };
    let result = match InvokeRequest::decode(input.as_slice()) {
        Ok(request) => match request.context {
            Some(context) => futures_executor::block_on(crate::handler::execute(
                handler,
                &request.payload,
                context,
            )),
            None => Err(Problem {
                r#type: "sdk/missing_context".into(),
                details: "Invocation context is missing".into(),
            }),
        },
        Err(error) => Err(Problem {
            r#type: "sdk/invalid_invocation".into(),
            details: format!("Invalid Protobuf invocation: {error}"),
        }),
    };
    let response = InvokeResponse {
        result: Some(match result {
            Ok(output) => invoke_response::Result::Output(output),
            Err(problem) => invoke_response::Result::Problem(problem),
        }),
    };
    let bytes = response.encode_to_vec();
    let Ok(len) = u32::try_from(bytes.len()) else {
        return 0;
    }; // On wasm32, a Vec cannot exceed the 32-bit address space.
    if len == 0 {
        return 0;
    }
    let boxed = bytes.into_boxed_slice();
    let ptr = u32::try_from(Box::into_raw(boxed).cast::<u8>().addr()).unwrap_or_default();
    (u64::from(ptr) << 32) | u64::from(len)
}
