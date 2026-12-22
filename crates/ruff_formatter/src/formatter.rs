use crate::buffer::BufferSnapshot;
use crate::builders::{FillBuilder, JoinBuilder};
use crate::prelude::*;
use crate::{Arguments, Buffer, FormatContext, FormatState, GroupId, VecBuffer};

/// Handles the formatting of a CST and stores the context how the CST should be formatted (user preferences).
/// The formatter is passed to the [Format] implementation of every node in the CST so that they
/// can use it to format their children.
pub struct Formatter<'buf, 'state, Context> {
    buffer: FormatterBuffer<'buf, 'state, Context>,
}

impl<'buf, 'state, Context> Formatter<'buf, 'state, Context> {
    /// Creates a new context that uses the given formatter context
    pub(crate) fn new(buffer: &'buf mut (dyn Buffer<Context = Context> + 'buf)) -> Self {
        Self {
            buffer: FormatterBuffer::Other(buffer),
        }
    }

    /// Writes directly to a vector while retaining the buffer adapters for specialized writes.
    pub(crate) fn new_vec(buffer: &'buf mut VecBuffer<'state, Context>) -> Self {
        Self {
            buffer: FormatterBuffer::Vec(buffer),
        }
    }

    /// Returns the format options
    pub fn options(&self) -> &Context::Options
    where
        Context: FormatContext,
    {
        self.context().options()
    }

    /// Returns the Context specifying how to format the current CST
    pub fn context(&self) -> &Context {
        self.state().context()
    }

    /// Returns a mutable reference to the context.
    pub fn context_mut(&mut self) -> &mut Context {
        self.state_mut().context_mut()
    }

    /// Creates a new group id that is unique to this document. The passed debug name is used in the
    /// [`std::fmt::Debug`] of the document if this is a debug build.
    /// The name is unused for production builds and has no meaning on the equality of two group ids.
    pub fn group_id(&self, debug_name: &'static str) -> GroupId {
        self.state().group_id(debug_name)
    }

    /// Joins multiple [Format] together without any separator
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ruff_formatter::format;
    /// use ruff_formatter::prelude::*;
    ///
    /// # fn main() -> FormatResult<()> {
    /// let formatted = format!(SimpleFormatContext::default(), [format_with(|f| {
    ///     f.join()
    ///         .entry(&token("a"))
    ///         .entry(&space())
    ///         .entry(&token("+"))
    ///         .entry(&space())
    ///         .entry(&token("b"))
    ///         .finish()
    /// })])?;
    ///
    /// assert_eq!(
    ///     "a + b",
    ///     formatted.print()?.as_code()
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn join<'a>(&'a mut self) -> JoinBuilder<'a, 'buf, 'state, (), Context> {
        JoinBuilder::new(self)
    }

    /// Joins the objects by placing the specified separator between every two items.
    ///
    /// ## Examples
    ///
    /// Joining different tokens by separating them with a comma and a space.
    ///
    /// ```
    /// use ruff_formatter::{format, format_args};
    /// use ruff_formatter::prelude::*;
    ///
    /// # fn main() -> FormatResult<()> {
    /// let formatted = format!(SimpleFormatContext::default(), [format_with(|f| {
    ///     f.join_with(&format_args!(token(","), space()))
    ///         .entry(&token("1"))
    ///         .entry(&token("2"))
    ///         .entry(&token("3"))
    ///         .entry(&token("4"))
    ///         .finish()
    /// })])?;
    ///
    /// assert_eq!(
    ///     "1, 2, 3, 4",
    ///     formatted.print()?.as_code()
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn join_with<'a, Joiner>(
        &'a mut self,
        joiner: Joiner,
    ) -> JoinBuilder<'a, 'buf, 'state, Joiner, Context>
    where
        Joiner: Format<Context>,
    {
        JoinBuilder::with_separator(self, joiner)
    }

    /// Concatenates a list of [`crate::Format`] objects with spaces and line breaks to fit
    /// them on as few lines as possible. Each element introduces a conceptual group. The printer
    /// first tries to print the item in flat mode but then prints it in expanded mode if it doesn't fit.
    ///
    /// ## Examples
    ///
    /// ```rust
    /// use ruff_formatter::prelude::*;
    /// use ruff_formatter::{format, format_args};
    ///
    /// # fn main() -> FormatResult<()> {
    /// let formatted = format!(SimpleFormatContext::default(), [format_with(|f| {
    ///     f.fill()
    ///         .entry(&soft_line_break_or_space(), &token("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"))
    ///         .entry(&soft_line_break_or_space(), &token("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"))
    ///         .entry(&soft_line_break_or_space(), &token("cccccccccccccccccccccccccccccc"))
    ///         .entry(&soft_line_break_or_space(), &token("dddddddddddddddddddddddddddddd"))
    ///         .finish()
    /// })])?;
    ///
    /// assert_eq!(
    ///     "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa bbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\ncccccccccccccccccccccccccccccc dddddddddddddddddddddddddddddd",
    ///     formatted.print()?.as_code()
    /// );
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// ```rust
    /// use ruff_formatter::prelude::*;
    /// use ruff_formatter::{format, format_args};
    ///
    /// # fn main() -> FormatResult<()> {
    /// let entries = vec![
    ///     token("<b>Important: </b>"),
    ///     token("Please do not commit memory bugs such as segfaults, buffer overflows, etc. otherwise you "),
    ///     token("<em>will</em>"),
    ///     token(" be reprimanded")
    /// ];
    ///
    /// let formatted = format!(SimpleFormatContext::default(), [format_with(|f| {
    ///     f.fill().entries(&soft_line_break(), entries.iter()).finish()
    /// })])?;
    ///
    /// assert_eq!(
    ///     &std::format!("<b>Important: </b>\nPlease do not commit memory bugs such as segfaults, buffer overflows, etc. otherwise you \n<em>will</em> be reprimanded"),
    ///     formatted.print()?.as_code()
    /// );
    /// # Ok(())
    /// # }
    /// ```
    pub fn fill<'a>(&'a mut self) -> FillBuilder<'a, 'buf, 'state, Context> {
        FillBuilder::new(self)
    }

    /// Write a provisional layout around the prefix. If it already breaks,
    /// leave only its content so the body can choose its own breaks.
    pub(crate) fn start_if_flat(
        &mut self,
        layout: tag::Layout,
        prefix: &dyn Format<Context>,
    ) -> FormatResult<bool> {
        let start = FormatElement::Tag(Tag::StartLayout(layout));
        if let FormatterBuffer::Vec(buffer) = &mut self.buffer {
            let index = buffer.len();
            buffer.write_element(start);
            prefix.fmt(&mut Formatter::new_vec(buffer))?;
            if buffer[index + 1..].will_break() {
                buffer.remove_element(index);
                return Ok(false);
            }
            return Ok(true);
        }

        // Inspect the raw prefix before a buffer adapter filters its elements.
        let mut buffer = VecBuffer::new(self.state_mut());
        prefix.fmt(&mut Formatter::new_vec(&mut buffer))?;
        let flat = !buffer.will_break();
        let prefix = buffer.into_vec();
        if flat {
            self.write_element(start);
        }
        self.write_elements(prefix);
        Ok(flat)
    }

    /// Formats `content` into an interned element without writing it to the formatter's buffer.
    pub(crate) fn intern(
        &mut self,
        content: &dyn Format<Context>,
    ) -> FormatResult<Option<FormatElement>> {
        let mut buffer = VecBuffer::new(self.state_mut());
        crate::write!(&mut buffer, [content])?;
        let elements = buffer.into_vec();

        Ok(self.intern_vec(elements))
    }

    pub fn intern_vec(&mut self, mut elements: Vec<FormatElement>) -> Option<FormatElement> {
        match elements.len() {
            0 => None,
            // Doesn't get cheaper than calling clone, use the element directly
            // SAFETY: Safe because of the `len == 1` check in the match arm.
            1 => Some(elements.pop().unwrap()),
            _ => Some(FormatElement::Interned(Interned::new(elements))),
        }
    }
}

impl<Context> Formatter<'_, '_, Context>
where
    Context: FormatContext,
{
    /// Take a snapshot of the state of the formatter
    #[inline]
    pub fn state_snapshot(&self) -> FormatterSnapshot {
        FormatterSnapshot {
            buffer: self.buffer.snapshot(),
        }
    }

    #[inline]
    /// Restore the state of the formatter to a previous snapshot
    pub fn restore_state_snapshot(&mut self, snapshot: FormatterSnapshot) {
        self.buffer.restore_snapshot(snapshot.buffer);
    }
}

impl<Context> Buffer for Formatter<'_, '_, Context> {
    type Context = Context;

    #[inline]
    fn write_element(&mut self, element: FormatElement) {
        self.buffer.write_element(element);
    }

    fn elements(&self) -> &[FormatElement] {
        self.buffer.elements()
    }

    #[inline]
    fn write_fmt(&mut self, arguments: Arguments<Self::Context>) -> FormatResult<()> {
        for argument in arguments.items() {
            argument.format(self)?;
        }
        Ok(())
    }

    fn state(&self) -> &FormatState<Self::Context> {
        self.buffer.state()
    }

    fn state_mut(&mut self) -> &mut FormatState<Self::Context> {
        self.buffer.state_mut()
    }

    fn snapshot(&self) -> BufferSnapshot {
        self.buffer.snapshot()
    }

    fn restore_snapshot(&mut self, snapshot: BufferSnapshot) {
        self.buffer.restore_snapshot(snapshot);
    }
}

/// Most formatting writes directly to a vector. Keep that path concrete so each
/// element does not require a virtual call. Adapters such as `RemoveSoftLinesBuffer`
/// still intercept writes, including snapshots and access to previously written elements.
enum FormatterBuffer<'buf, 'state, Context> {
    Vec(&'buf mut VecBuffer<'state, Context>),
    Other(&'buf mut dyn Buffer<Context = Context>),
}

impl<Context> Buffer for FormatterBuffer<'_, '_, Context> {
    type Context = Context;

    #[inline]
    fn write_element(&mut self, element: FormatElement) {
        match self {
            Self::Vec(buffer) => buffer.write_element(element),
            Self::Other(buffer) => buffer.write_element(element),
        }
    }

    fn elements(&self) -> &[FormatElement] {
        match self {
            Self::Vec(buffer) => buffer.elements(),
            Self::Other(buffer) => buffer.elements(),
        }
    }

    fn state(&self) -> &FormatState<Context> {
        match self {
            Self::Vec(buffer) => buffer.state(),
            Self::Other(buffer) => buffer.state(),
        }
    }

    fn state_mut(&mut self) -> &mut FormatState<Context> {
        match self {
            Self::Vec(buffer) => buffer.state_mut(),
            Self::Other(buffer) => buffer.state_mut(),
        }
    }

    fn snapshot(&self) -> BufferSnapshot {
        match self {
            Self::Vec(buffer) => buffer.snapshot(),
            Self::Other(buffer) => buffer.snapshot(),
        }
    }

    fn restore_snapshot(&mut self, snapshot: BufferSnapshot) {
        match self {
            Self::Vec(buffer) => buffer.restore_snapshot(snapshot),
            Self::Other(buffer) => buffer.restore_snapshot(snapshot),
        }
    }
}

/// Snapshot of the formatter state  used to handle backtracking if
/// errors are encountered in the formatting process and the formatter
/// has to fallback to printing raw tokens
///
/// In practice this only saves the set of printed tokens in debug
/// mode and compiled to nothing in release mode
pub struct FormatterSnapshot {
    buffer: BufferSnapshot,
}
