extern crate cairo_lang_macro;
extern crate cairo_lang_parser;
extern crate cairo_lang_syntax;

use cairo_lang_macro::{derive_macro, quote, ProcMacroResult, TokenStream};
use cairo_lang_parser::utils::SimpleParserDatabase;
use cairo_lang_syntax::node::helpers::QueryAttrs;
use cairo_lang_syntax::node::kind::SyntaxKind::ItemStruct;
use cairo_lang_syntax::node::{ast, TypedSyntaxNode};

#[derive_macro]
pub fn introspect(token_stream: TokenStream) -> ProcMacroResult {
    let db = SimpleParserDatabase::default();
    let (root_node, _diagnostics) = db.parse_token_stream(&token_stream);

    for n in root_node.descendants(&db) {
        match n.kind(&db) {
            ItemStruct => {
                let struct_ast = ast::ItemStruct::from_syntax_node(&db, n);

                // get an iterator on derive attributes
                let derive_attrs = struct_ast.attributes(&db).query_attr(&db, "derive");

                // just use the iterator, the crash happens while looping on the iterator whatever we do
                let _attrs: Vec<String> = derive_attrs.map(|_| "".to_string()).collect();
            }
            _ => {}
        }
    }

    ProcMacroResult::new(quote! {})
}
