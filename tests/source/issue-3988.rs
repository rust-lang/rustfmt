//@ rustfmt-normalize_doc_attributes: true
//@ rustfmt-max_width: 10

mod a {
    mod b {
        #[doc = "test"]fn foo() -> () {}
        #[inline]fn bar() -> () {}
        fn baz() -> () {}
        #[reallylongattributethatwontberewritten]fn buz() -> () {}

        fn a() -> () {} fn b() -> () {}

        #[inline] /** x */ fn gah() {}
    }
}
