//! A row's kind and inline fields share sixteen bytes. All writes go through a named
//! field setter so they cannot overwrite the kind in the last byte.

use std::fmt;
use std::mem::offset_of;

use crate::NodeKind;

use super::children::{Children, Field, Pending};
use super::{AstNodeId, Interval, List, NodeList, SyntaxNode, split_words};

#[derive(Copy, Clone)]
#[repr(C)]
struct TaggedBytes {
    fields: [u8; 15],
    kind: NodeKind,
}

#[derive(Copy, Clone)]
#[cfg_attr(feature = "get-size", derive(get_size2::GetSize))]
#[repr(C)]
pub(super) struct Row {
    // Safety invariant: All 16 bytes are initialized and form a valid
    // `TaggedBytes`, including a valid `NodeKind` discriminant at byte 15.
    payload: Payload,
}

impl Row {
    #[inline]
    pub(super) fn arguments_args(&self) -> u64 {
        let [start, _] = split_words(self.arguments_items());
        Interval::new(start as usize, self.arguments_positional_len() as usize).encode()
    }

    #[inline]
    pub(super) fn arguments_keywords(&self) -> u64 {
        let [start, len] = split_words(self.arguments_items());
        let split = self.arguments_positional_len();
        Interval::new(start as usize + split as usize, (len - split) as usize).encode()
    }

    pub(super) const fn new(kind: NodeKind) -> Self {
        // The repr(C) union starts every member at offset zero. The layout
        // assertions below show that the 15 bytes and the repr(u8) kind fill
        // the entire payload without padding.
        Self {
            payload: Payload {
                raw: TaggedBytes {
                    fields: [0; 15],
                    kind,
                },
            },
        }
    }

    #[inline]
    pub(super) const fn kind(&self) -> NodeKind {
        // SAFETY: By the payload invariant, `raw.kind` is a valid NodeKind.
        #[expect(unsafe_code)]
        unsafe {
            self.payload.raw.kind
        }
    }

    /// Borrows adjacent child handles in source order. An absent optional endpoint
    /// is stored as zero. Inline integers use little-endian byte order.
    #[inline]
    fn inline_children<
        const START: usize,
        const LEN: usize,
        const OPTIONAL_FIRST: bool,
        const OPTIONAL_LAST: bool,
    >(
        &self,
    ) -> &[u32] {
        const { assert!(START + LEN <= 3) };
        // SAFETY: The repr(C) union aligns `words` at offset zero. By the payload
        // invariant the first 12 bytes are initialized, and every bit pattern is
        // valid for u32. Borrowing `self` keeps the array live and immutable.
        #[expect(unsafe_code)]
        let words = unsafe { &self.payload.words };
        let words = &words[START..START + LEN];
        let words = if OPTIONAL_FIRST {
            words.strip_prefix(&[0]).unwrap_or(words)
        } else {
            words
        };
        if OPTIONAL_LAST {
            words.strip_suffix(&[0]).unwrap_or(words)
        } else {
            words
        }
    }

    /// Reads a field shared by several layouts in the generated descendant or string-part walk.
    #[inline]
    fn inline_word<const OFFSET: usize, const WIDTH: usize>(&self) -> u64 {
        const { assert!(WIDTH <= 8 && OFFSET + WIDTH <= offset_of!(TaggedBytes, kind)) };
        // SAFETY: By the payload invariant, `raw` is a valid TaggedBytes. Its
        // byte array stays live and immutable for the shared borrow of `self`.
        #[expect(unsafe_code)]
        let bytes = unsafe { &self.payload.raw.fields };
        let mut word = [0; 8];
        word[..WIDTH].copy_from_slice(&bytes[OFFSET..OFFSET + WIDTH]);
        u64::from_le_bytes(word)
    }
}

impl fmt::Debug for Row {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Row")
            .field("kind", &self.kind())
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "get-size")]
impl get_size2::GetSize for Payload {}

// Generate each union member, its accessors, and its layout checks from one field list.
// The members stay private even to the rest of the AST implementation.
macro_rules! node_payloads {
    ($($kind:ident($arm:ident) {
        $($( [$pad:ident; $gap:literal] )?
          $field:ident: $ty:ident at $offset:literal => $get:ident, $set:ident;)+
    })+) => {
        #[derive(Clone, Copy)]
        #[repr(C, align(8))]
        union Payload {
            raw: TaggedBytes,
            words: [u32; 3],
            $($arm: $kind,)+
        }

        $(
            #[derive(Clone, Copy)]
            #[repr(C)]
            struct $kind {
                $($( $pad: [u8; $gap], )? $field: $ty,)+
            }

            const _: () = {
                $(assert!(offset_of!($kind, $field) == $offset);
                  assert!($offset + size_of::<$ty>() <= offset_of!(TaggedBytes, kind));)+
            };

            impl Row {
                $(
                    #[inline]
                    pub(super) fn $get(&self) -> $ty {
                        debug_assert_eq!(self.kind(), NodeKind::$kind);
                        // SAFETY: The repr(C) union and struct align this field.
                        // By the payload invariant its bytes are initialized, and all
                        // bit patterns are valid for the generated unsigned integer
                        // types, regardless of the kind checked in debug builds.
                        #[expect(unsafe_code)]
                        $ty::from_le(unsafe { self.payload.$arm.$field })
                    }

                    #[inline]
                    pub(super) fn $set(&mut self, value: $ty) {
                        debug_assert_eq!(self.kind(), NodeKind::$kind);
                        // The offset checks put this integer entirely before the kind.
                        // Assign only the field, since copying a whole union member
                        // could overwrite initialized bytes with uninitialized padding.
                        self.payload.$arm.$field = value.to_le();
                    }
                )+
            }
        )+
    };
}

include!("row/generated.rs");

const _: () = {
    assert!(size_of::<NodeKind>() == 1 && offset_of!(TaggedBytes, kind) == 15);
    assert!(size_of::<TaggedBytes>() == 16 && size_of::<Payload>() == 16);
    assert!(size_of::<Row>() == 16 && align_of::<Row>() == 8);
};

#[cfg(test)]
mod tests {
    use super::{NodeKind, Row};

    #[test]
    fn updating_a_function_flag_preserves_the_name_and_kind() {
        let mut row = Row::new(NodeKind::StmtFunctionDef);
        row.set_stmt_function_def_name(42);
        row.set_stmt_function_def_is_async(1);

        assert_eq!(row.kind(), NodeKind::StmtFunctionDef);
        assert_eq!(row.stmt_function_def_is_async(), 1);
        assert_eq!(row.stmt_function_def_name(), 42);
    }
}
