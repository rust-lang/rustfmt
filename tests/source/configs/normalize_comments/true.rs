//@ rustfmt-normalize_comments: true
// Normalize comments

// Lorem ipsum:
fn dolor() -> usize {}

/* sit amet: */
fn adipiscing() -> usize {}

// #652
////////////////////////////////////////////////////////////////////////////////
// Basic slice extension methods
////////////////////////////////////////////////////////////////////////////////

pub struct Issue6426 {
    /* 0x34 */ // _buf2: Buf<0x4>, // padding
    /* 0x4C */ pub field: u32,
}

struct A {
    x: usize,
    /* protected int[] observed; */
    /* (int, int)[] stack; */
}

struct B {
    x: usize,
    /* protected int[] observed;
     * some more details here */
    /* (int, int)[] stack; */
}

pub struct BlankLines {
    /* a */

    /* b */
    pub a_b: u32,

    /* a */

    // b
    pub a_line: u32,

    /* multi 1
     * line 2 */

    /* multi 2
     * line 2 */
    pub multi_multi: u32,

    /* a */


    /* b */
    pub two_blank_block: u32,

    /* c */


    // d
    pub two_blank_line: u32,
}

fn f(a: u32 /* a */, /* b */) {}

struct LastFieldBlockLine {
    x: u32, /* a */ // b
}

struct LastFieldBlockLineCloser {
    x: u32, /* a */ // avoid */ here
}

struct LastFieldBlockBlock {
    x: u32, /* a */ /* b */
}

fn g(a: u32 /* a */ /* b */, /* c */) {}
