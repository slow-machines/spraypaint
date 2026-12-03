# spraypaint

Terminal string styling for Rust: text is marked up with styles and rendered as escape sequences suited to the terminal it is written to.

## Language

**Template**:
The string literal given to `paint!` or `styled!`, containing plain text, spans and interpolated expressions.
_Avoid_: Format string, pattern

**Span**:
A region of a template, written `{style text}`, whose content carries one or more style tokens. Spans may contain other spans.
_Avoid_: Styled block, tag, segment

**Interpolation**:
A brace group in a template, written `{expr}` or `{expr:spec}`, whose value is formatted into the output.
_Avoid_: Placeholder, argument, substitution

**Run**:
A stretch of output that carries a single merged style; nested spans are flattened into sibling runs.
_Avoid_: Chunk, piece, fragment

**Stream**:
One of the two destinations a colour level is tracked for: stdout or stderr.
_Avoid_: Target, output, sink

**Style token**:
A single word naming one colour, background or attribute inside a span, such as `red`, `on_blue`, `bold` or the colour literal `#ff8800`.
_Avoid_: Style name, modifier, keyword

**Colour level**:
The tier of colour capability a terminal has: none, 16 colours, 256 colours or truecolour.
_Avoid_: Colour support, colour mode, colour depth

**Downgrade**:
Mapping a colour to its nearest equivalent at a lower colour level.
_Avoid_: Fallback, degrade, approximate
