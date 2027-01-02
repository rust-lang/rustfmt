//@ rustfmt-wrap_comments: true

pub mod lists_and_block_quotes {
    /// - [`queue_user_requested_email_otp`](fn@super::queue_user_requested_email_otp), over the channel.
    pub fn a() {}

    /// * [`queue_user_requested_email_otp`](struct@super::QueueUserRequestedEmailOtp), over the channel.
    pub fn b() {}

    /// 1. [`queue_user_requested_email_otp`](super::queue_user_requested_email_otp_abc), over the channel.
    pub fn c() {}

    /// > [`queue_user_requested_email_otp`](some/path/queue_user_requested_email_otp.html), over it.
    pub fn d() {}
}

// Inline link in a single-line block comment.
/* - [link](http://example.com) some text */

pub mod multiline_itemized_block_with_link {
    /// - [link](http://example.com) some text
    ///   continued description
    pub fn f1() {}
}

pub mod link_in_first_of_two_items {
    /// - [link](http://example.com) some text
    /// - second item
    pub fn f2() {}
}
