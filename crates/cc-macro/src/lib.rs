use proc_macro::TokenStream;
use proc_macro2::Span;
use quote::{quote, ToTokens};
use syn::{parse_macro_input, parse_quote, Expr, Ident, LitStr, Token};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;

struct QueryWhereInput {
    conn: Expr,
    sql: LitStr,
    params: Expr,
    db_type: Ident,
}

impl Parse for QueryWhereInput {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let conn = input.parse()?;
        input.parse::<Token![,]>()?;
        let sql = input.parse()?;
        input.parse::<Token![,]>()?;
        let params = input.parse()?;
        input.parse::<Token![,]>()?;
        let db_type = input.parse()?;

        Ok(Self { conn, sql, params, db_type })
    }
}

// 新增占位符验证函数
fn parse_placeholder(param: &str) -> syn::Result<Ident> {
    // 空字符串检查
    if param.is_empty() {
        return Err(syn::Error::new(
            Span::call_site(),
            "Empty placeholder detected"
        ));
    }

    // 数字开头的处理
    let normalized = if param.starts_with(|c: char| c.is_ascii_digit()) {
        format!("_{}", param)
    } else {
        param.to_string()
    };

    // 验证标识符合法性
    if normalized.contains(|c: char| !c.is_alphanumeric() && c != '_') {
        return Err(syn::Error::new(
            Span::call_site(),
            format!("Invalid placeholder: '{}'", param)
        ));
    }

    Ok(Ident::new(&normalized, Span::call_site()))
}

fn handle_placeholder(param: &str) -> Ident {
    if param.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
        return Ident::new(&format!("_{}", param), Span::call_site());
    }
    syn::parse_str(param).unwrap_or_else(|_| {
        Ident::new(param, Span::call_site())
    })
}

#[proc_macro]
pub fn query_where(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as QueryWhereInput);
    let sql = input.sql.value();
    let params = input.params;
    let db_type = input.db_type;

    let mut expanded_sql = String::new();
    let mut bindings = Vec::new();
    let mut position = 1;

    // 解析占位符并生成参数绑定逻辑
    let parts: Vec<&str> = sql.split(':').collect();
    expanded_sql.push_str(parts[0]);

    for part in parts[1..].iter() {
        // let (param, rest) = part.split_once(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or((part, ""));
        let (param, rest) = part.split_once(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or((part, ""));
        let param_ident = handle_placeholder(param);
        
        // // 修改参数解析部分，添加数字参数支持
        // let param_ident = if let Ok(ident) = syn::parse_str::<Ident>(param) {
        //     ident
        // } else {
        //     // 处理数字参数
        //     Ident::new(&format!("_{}", param), Span::call_site())
        // };

        // 替换原来的 unwrap 代码：
        // let param_ident: Ident = syn::parse_str(param).unwrap();
        let param_expr = quote! { #params.#param_ident };

        // 处理Vec类型参数
        if let Ok(vec_type) = syn::parse::<syn::Type>(param.parse().unwrap()) {
            if is_vec_type(&vec_type) {
                expanded_sql.push_str(&format!(
                    "{} {}",
                    if position > 1 { "AND" } else { "" },
                    handle_vec_param(&db_type, &param_ident, &mut position)
                ));
                bindings.push(quote! {
                    for item in &#param_expr {
                        query = query.bind(item);
                    }
                });
                continue;
            }
        }

        // 处理普通参数
        let placeholder = match db_type.to_string().as_str() {
            "Postgres" => format!("${}", position),
            _ => "?".to_string(),
        };
        expanded_sql.push_str(&placeholder);
        expanded_sql.push_str(rest);
        bindings.push(quote! { query = query.bind(#param_expr); });
        position += 1;
    }

    let expanded = quote! {
        {
            let mut query = sqlx::query_as::<_, _>(#expanded_sql);
            #(#bindings)*
            query
        }
    };

    expanded.into()
}

fn is_vec_type(ty: &syn::Type) -> bool {
    if let syn::Type::Path(type_path) = ty {
        type_path.path.segments.last().map(|s| s.ident == "Vec").unwrap_or(false)
    } else {
        false
    }
}

fn handle_vec_param(db_type: &Ident, param: &Ident, position: &mut i32) -> String {
    let placeholder = match db_type.to_string().as_str() {
        "Postgres" => (0..).map(|i| format!("${}", *position + i)).collect::<Vec<_>>().join(", "),
        _ => (0..).map(|_| "?").collect::<Vec<_>>().join(", ")
    };

    let condition = format!(
        "(CASE WHEN (array_length(:{}[], 1) > 0) THEN {} IN ({}) ELSE true END)",
        param, param, placeholder
    );

    *position += 1;
    condition
}