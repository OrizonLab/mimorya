//! What a file joined to a message may be, and what of the files a request
//! gives the model (ADR-262). A document keeps to the limits of a deposited
//! one (`documents::limits`).

/// An image's size, as joined: its base64, as the providers receive it,
/// within the 5 Mo Anthropic accepts.
pub const MAX_IMAGE_BYTES: usize = 3_932_160;
/// An image's width or height, in pixels: beyond, a provider refuses the
/// whole request, and every later one of its conversation.
pub const MAX_IMAGE_SIDE: u32 = 8_000;
/// The files one message joins.
pub const MAX_PER_MESSAGE: usize = 5;
/// The files a person joined and has not sent yet: beyond, a new one is
/// refused until they send or withdraw some.
pub const MAX_UNSENT: i64 = 20;
/// The hours a file joined and never sent is kept: the retention pass
/// deletes it after.
pub const UNSENT_HOURS: i64 = 24;
/// The characters of one document a request gives the model.
pub const MAX_FILE_CHARS: usize = 100_000;
/// The characters of all the documents a request gives the model, its own
/// and those of the earlier messages it replays.
pub const CONTEXT_CHARS: usize = 200_000;
/// The characters below which what is left of `CONTEXT_CHARS` gives no
/// document: a few lines of one would mislead more than its name.
pub const MIN_CUT_CHARS: usize = 2_000;
/// The images a request gives the model, its own and those of the earlier
/// messages it replays.
pub const CONTEXT_IMAGES: usize = 10;
/// The bytes of all the images a request gives the model: 20 Mio once in
/// base64, well within the 32 Mo a request to Anthropic may weigh, text
/// included. Four images at their bound, more when lighter.
pub const CONTEXT_IMAGE_BYTES: usize = 4 * MAX_IMAGE_BYTES;
