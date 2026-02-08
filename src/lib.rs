#![warn(
    clippy::all,
    clippy::pedantic,
    clippy::style,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason,
    clippy::as_underscore,
    clippy::cfg_not_test,
    clippy::cognitive_complexity,
    clippy::deref_by_slicing,
    clippy::disallowed_script_idents,
    clippy::doc_include_without_cfg,
    clippy::doc_paragraphs_missing_punctuation,
    clippy::empty_enum_variants_with_brackets,
    clippy::empty_structs_with_brackets,
    clippy::error_impl_error,
    clippy::field_scoped_visibility_modifiers,
    clippy::impl_trait_in_params,
    clippy::infinite_loop,
    clippy::integer_division,
    clippy::let_underscore_must_use,
    clippy::multiple_inherent_impl,
    clippy::needless_raw_strings,
    clippy::panic,
    clippy::partial_pub_fields,
    clippy::redundant_test_prefix,
    clippy::redundant_type_annotations,
    clippy::renamed_function_params,
    clippy::same_name_method,
    clippy::self_named_module_files,
    clippy::shadow_unrelated,
    clippy::suspicious_xor_used_as_pow,
    clippy::implicit_return
)]
#![allow(
    clippy::wildcard_imports,
    clippy::needless_return,
    clippy::manual_let_else,
    reason = "I like them better"
)]

use worker::*;

mod server;

#[event(fetch)]
async fn fetch(req: Request, env: Env, context: Context) -> Result<Response> {
    let url = req.url()?;
    if url.path().starts_with("/api/") {
        return server::api(req, env, context).await;
    }

    return env.assets("ASSETS")?.fetch_request(req).await;
}
