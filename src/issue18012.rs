#![warn(clippy::overly_complex_bool_expr)]

#[expect(clippy::overly_complex_bool_expr)]
fn issue18012() {
    let opt = Some(1);
    let (a, b, c) = (true, false, true);

    if let Some(_) = opt
        && (a || b || c && (a || b))
    //~^ overly_complex_bool_expr
    {}
}
