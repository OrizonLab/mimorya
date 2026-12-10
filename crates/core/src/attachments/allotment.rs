//! What a request gives the model of the files joined to its conversation
//! (ADR-262): its own message's first, then those of the earlier messages
//! it replays, the newest first, within a budget of characters and of
//! images. A document beyond its own bound is cut; one the budget no longer
//! holds is cut to what is left, or only named when too little is; an
//! image beyond the budget, in number or in bytes, is only named. The model
//! is told which.

use super::limits::{
    CONTEXT_CHARS, CONTEXT_IMAGE_BYTES, CONTEXT_IMAGES, MAX_FILE_CHARS, MIN_CUT_CHARS,
};

/// One file as the allotment weighs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weighed {
    /// An image, by its bytes.
    Image(usize),
    /// A document, by the characters of its text.
    Document(usize),
}

/// What a request gives of one file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Allotted {
    /// The image, or the document's whole text.
    Whole,
    /// The first characters of the document's text.
    Cut(usize),
    /// Its name alone.
    Named,
}

/// What a request gives of each file of `messages`, each message's files
/// in their order, the newest message first.
pub fn allot(messages: &[Vec<Weighed>]) -> Vec<Vec<Allotted>> {
    let mut chars = CONTEXT_CHARS;
    let mut images = CONTEXT_IMAGES;
    let mut image_bytes = CONTEXT_IMAGE_BYTES;
    messages
        .iter()
        .map(|files| {
            files
                .iter()
                .map(|file| match *file {
                    Weighed::Image(bytes) if images > 0 && bytes <= image_bytes => {
                        images -= 1;
                        image_bytes -= bytes;
                        Allotted::Whole
                    }
                    Weighed::Image(_) => Allotted::Named,
                    Weighed::Document(total) => {
                        let wanted = total.min(MAX_FILE_CHARS);
                        if wanted <= chars {
                            chars -= wanted;
                            if wanted == total {
                                Allotted::Whole
                            } else {
                                Allotted::Cut(wanted)
                            }
                        } else if chars >= MIN_CUT_CHARS {
                            let kept = chars;
                            chars = 0;
                            Allotted::Cut(kept)
                        } else {
                            Allotted::Named
                        }
                    }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::limits::MAX_IMAGE_BYTES;
    use super::*;

    #[test]
    fn the_newest_message_comes_first_then_the_earlier_ones_while_the_budget_holds() {
        let photo = Weighed::Image(1_000);
        let short = Weighed::Document(1_000);
        let long = Weighed::Document(150_000);
        let allotted = allot(&[
            vec![long, photo],
            vec![Weighed::Document(80_000)],
            vec![Weighed::Document(30_000), short],
        ]);
        assert_eq!(
            allotted,
            [
                // Cut to its own bound: 100 000 of the 200 000 used.
                vec![Allotted::Cut(MAX_FILE_CHARS), Allotted::Whole],
                vec![Allotted::Whole],
                // 20 000 left: the first is cut to them, the second named.
                vec![Allotted::Cut(20_000), Allotted::Named],
            ]
        );
    }

    #[test]
    fn too_little_left_names_a_document_and_images_stop_at_their_budget() {
        let allotted = allot(&[
            vec![Weighed::Document(CONTEXT_CHARS - MIN_CUT_CHARS + 1)],
            vec![Weighed::Document(MIN_CUT_CHARS)],
        ]);
        // Cut to its bound, 100 000 left: the next is whole.
        assert_eq!(allotted[1], [Allotted::Whole]);
        let full = allot(&[
            vec![Weighed::Document(MAX_FILE_CHARS); 2],
            vec![Weighed::Document(MIN_CUT_CHARS - 1)],
        ]);
        assert_eq!(full[1], [Allotted::Named]);
        let images = allot(&[vec![Weighed::Image(1_000); CONTEXT_IMAGES + 2]]);
        assert_eq!(images[0][CONTEXT_IMAGES - 1], Allotted::Whole);
        assert_eq!(
            images[0][CONTEXT_IMAGES..],
            [Allotted::Named, Allotted::Named]
        );
    }

    #[test]
    fn images_stop_at_their_bytes_and_a_lighter_one_still_goes() {
        let heavy = Weighed::Image(MAX_IMAGE_BYTES);
        let allotted = allot(&[
            vec![heavy, heavy],
            vec![heavy, heavy],
            vec![heavy, Weighed::Image(1), Weighed::Document(10)],
        ]);
        // Four at their bound fill the budget: the fifth is named, a
        // lighter one would need more room than is left, the document goes.
        assert_eq!(
            allotted,
            [
                vec![Allotted::Whole, Allotted::Whole],
                vec![Allotted::Whole, Allotted::Whole],
                vec![Allotted::Named, Allotted::Named, Allotted::Whole],
            ]
        );
        let lighter = allot(&[
            vec![Weighed::Image(CONTEXT_IMAGE_BYTES - 10)],
            vec![Weighed::Image(11), Weighed::Image(10)],
        ]);
        assert_eq!(lighter[1], [Allotted::Named, Allotted::Whole]);
    }

    #[test]
    fn an_empty_document_is_whole() {
        assert_eq!(allot(&[vec![Weighed::Document(0)]]), [[Allotted::Whole]]);
    }
}
