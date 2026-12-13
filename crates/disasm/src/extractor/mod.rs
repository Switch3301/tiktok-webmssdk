pub mod bytecode;
pub mod classify;
pub mod handlers;
pub mod normalize;
pub mod prims;
pub mod recipes;
pub mod string_pool;
pub mod vm_info;

use anyhow::{Context, Result};
use oxc_allocator::Allocator;
use oxc_ast::ast::Program;
use oxc_parser::Parser;
use oxc_span::SourceType;

pub struct Parsed<'a> {
    pub program: &'a Program<'a>,
    pub src: &'a str,
}

pub fn parse<'a>(alloc: &'a Allocator, src: &'a str) -> Result<&'a Program<'a>> {
    let st = SourceType::default().with_module(false);
    let parsed = Parser::new(alloc, src, st).parse();
    if !parsed.errors.is_empty() {
        let msgs: Vec<String> = parsed.errors.iter().map(|e| e.to_string()).collect();
        anyhow::bail!("parse errors: {}", msgs.join("; "));
    }
    let prog = alloc.alloc(parsed.program);
    Ok(prog as &Program<'a>)
}

pub struct Extracted {
    pub bytecode: Vec<u8>,
    pub vm_info: vm_info::VmInfo,
    pub prims: prims::PrimMap,
    pub handlers: Vec<handlers::OpSpec>,
    pub string_pool: Option<string_pool::StringPool>,
}

pub fn extract(src: &str) -> Result<Extracted> {
    let alloc = Allocator::default();
    let prog = parse(&alloc, src).context("parse")?;

    let (b64_blob, _) = bytecode::find_bytecode_b64(prog).context("find bytecode b64")?;
    let bytecode = bytecode::decode_inflate(&b64_blob).context("decode+inflate")?;

    let vm_info = vm_info::extract(prog).context("extract vm_info")?;
    let prim_map = prims::extract(prog).context("extract prims")?;
    let specs = handlers::extract_with_prims(prog, &prim_map).context("extract handlers")?;

    let resolved = string_pool::resolve_top_strings(prog);
    let pool = match string_pool::extract(prog, &resolved) {
        Ok(p) => Some(p),
        Err(e) => {
            eprintln!("string_pool: {e:#}");
            None
        }
    };

    Ok(Extracted {
        bytecode,
        vm_info,
        prims: prim_map,
        handlers: specs,
        string_pool: pool,
    })
}
