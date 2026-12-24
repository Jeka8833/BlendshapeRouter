//! Translates the formulas.

fn main() {
    for name in ["ifacialmocap", "meowface", "foxyface", "livelink", "babble"] {
        blendshape_router_build::compile(format!("formulas/{name}.toml"));
    }
}
