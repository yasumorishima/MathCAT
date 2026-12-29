// Tests for chemistry in Japanese braille. The sources are listed at the start of the chemistry rules in Japanese_Rules.yaml.
use crate::common::*;
use anyhow::Result;

#[test]
fn chem_o2() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠕⠆");
}

#[test]
fn chem_s8() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">S</mi><mn>8</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠎⠦");
}

#[test]
fn chem_c60() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">C</mi><mn>60</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠖⠴");
}

#[test]
fn chem_h2o() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠕");
}

#[test]
fn chem_nacl2() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mn>2</mn><mi mathvariant="normal">Na</mi><mi mathvariant="normal">Cl</mi></math>"#;
    return test_braille("Japanese", expr, "⠼⠃⠠⠝⠁⠉⠇");
}

#[test]
fn chem_sucrose() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">C</mi><mn>12</mn></msub><msub><mi mathvariant="normal">H</mi><mn>22</mn></msub><msub><mi mathvariant="normal">O</mi><mn>11</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠂⠆⠓⠆⠆⠕⠂⠂");
}

#[test]
fn chem_carboxyl() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mo>-</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠈⠉⠕⠕⠓");
}

#[test]
fn chem_nh42so4() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-formula"><msub><mrow><mo>(</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>4</mn></msub><mo>)</mo></mrow><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠣⠝⠓⠲⠜⠆⠎⠕⠲");
}

#[test]
fn chem_nox() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">O</mi><mi>x</mi></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠕⠰⠭");
}

#[test]
fn chem_cnh2n() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">C</mi><mi>n</mi></msub><msub><mi mathvariant="normal">H</mi><mrow><mn>2</mn><mi>n</mi></mrow></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠰⠝⠓⠰⠦⠼⠃⠝⠴");
}

#[test]
fn chem_letters() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi>a</mi><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><mi>b</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>→</mo><mi>c</mi><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠁⠠⠝⠆⠀⠢⠀⠃⠠⠓⠆⠀⠒⠕⠀⠉⠠⠝⠓⠒");
}

#[test]
fn chem_caoh2() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">OH</mi><mo>)</mo></mrow><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠣⠕⠓⠜⠆");
}

#[test]
fn chem_r_cooh() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">R</mi><mo>-</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠗⠈⠉⠕⠕⠓");
}

#[test]
fn chem_sulfide() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">S</mi><mrow><mn>2</mn><mo>−</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠎⠄⠔⠔");
}

#[test]
fn chem_fe3() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">Fe</mi><mrow><mn>3</mn><mo>+</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠋⠑⠄⠢⠢⠢");
}

#[test]
fn chem_mn7() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">Mn</mi><mrow><mn>7</mn><mo>+</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠍⠝⠄⠼⠛⠢");
}

#[test]
fn chem_mnn() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">Mn</mi><mrow><mi>n</mi><mo>+</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠍⠝⠄⠝⠢");
}

#[test]
fn chem_nacl_ions() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Na</mi><mi mathvariant="normal">Cl</mi><mo>→</mo><msup><mi mathvariant="normal">Na</mi><mo>+</mo></msup><mo>+</mo><msup><mi mathvariant="normal">Cl</mi><mo>−</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠁⠉⠇⠀⠒⠕⠀⠝⠁⠄⠢⠀⠢⠀⠉⠇⠄⠔");
}

#[test]
fn chem_h2so4_ions() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-equation"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>→</mo><mn>2</mn><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>+</mo><msubsup><mi mathvariant="normal">SO</mi><mn>4</mn><mrow><mn>2</mn><mo>−</mo></mrow></msubsup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠎⠕⠲⠀⠒⠕⠀⠼⠃⠠⠓⠄⠢⠀⠢⠀⠎⠕⠲⠄⠔⠔");
}

#[test]
fn chem_cunh34() -> Result<()> {
    // 2019 changes
    let expr = r#"<math intent=":chemical-formula"><msup><mrow><mo>[</mo><mi mathvariant="normal">Cu</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mo>)</mo></mrow><mn>4</mn></msub><mo>]</mo></mrow><mrow><mn>2</mn><mo>+</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠉⠥⠣⠝⠓⠒⠜⠲⠾⠄⠄⠢⠢");
}

#[test]
fn chem_conc_h() -> Result<()> {
    // 2019 changes
    let expr = r#"<math intent=":chemical-formula"><mrow><mo>[</mo><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠓⠄⠢⠾⠄");
}

#[test]
fn chem_cuso4() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>⋅</mo><mn>5</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠎⠕⠲⠐⠼⠑⠠⠓⠆⠕");
}

#[test]
fn chem_o8() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">O</mi><mprescripts/><mn>8</mn><none/></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠕⠼⠦");
}

#[test]
fn chem_c14() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">C</mi><mprescripts/><none/><mn>14</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠼⠁⠙");
}

#[test]
fn chem_u235() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠥⠼⠔⠆⠃⠉⠑");
}

#[test]
fn chem_xza() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">X</mi><mprescripts/><mi mathvariant="normal">Z</mi><mi mathvariant="normal">A</mi></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠭⠰⠠⠵⠘⠠⠁");
}

#[test]
fn chem_electron() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">e</mi><mo>−</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠑⠄⠔");
}

#[test]
fn chem_pion() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">π</mi><mo>+</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠈⠏⠄⠢");
}

#[test]
fn chem_neutron() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠝⠼⠴⠁");
}

#[test]
fn chem_cl_e() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Cl</mi><mo>+</mo><msup><mi mathvariant="normal">e</mi><mo>−</mo></msup><mo>→</mo><msup><mi mathvariant="normal">Cl</mi><mo>−</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠇⠀⠢⠀⠰⠑⠄⠔⠀⠒⠕⠀⠉⠇⠄⠔");
}

#[test]
fn chem_fission() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mmultiscripts><mi mathvariant="normal">U</mi><mprescripts/><mn>92</mn><mn>235</mn></mmultiscripts><mo>+</mo><mmultiscripts><mi mathvariant="normal">n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts><mo>→</mo><mmultiscripts><mi mathvariant="normal">Ba</mi><mprescripts/><mn>56</mn><mn>141</mn></mmultiscripts><mo>+</mo><mmultiscripts><mi mathvariant="normal">Kr</mi><mprescripts/><mn>36</mn><mn>92</mn></mmultiscripts><mo>+</mo><mn>3</mn><mmultiscripts><mi mathvariant="normal">n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠥⠼⠔⠆⠃⠉⠑⠀⠢⠀⠰⠝⠼⠴⠁⠀⠒⠕⠀⠃⠁⠼⠢⠖⠁⠙⠁⠀⠢⠀⠅⠗⠼⠒⠖⠊⠃⠀⠢⠀⠼⠉⠰⠝⠼⠴⠁");
}

#[test]
fn chem_heat() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Na</mi><mrow><mo>(</mo><mi mathvariant="normal">s</mi><mo>)</mo></mrow><mo>+</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><msub><mi mathvariant="normal">Cl</mi><mn>2</mn></msub><mrow><mo>(</mo><mi mathvariant="normal">g</mi><mo>)</mo></mrow><mo>=</mo><mi mathvariant="normal">Na</mi><mi mathvariant="normal">Cl</mi><mrow><mo>(</mo><mi mathvariant="normal">s</mi><mo>)</mo></mrow><mo>+</mo><mn>411.6</mn><mi mathvariant="normal">kJ</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠁⠀⠶⠰⠎⠶⠀⠢⠀⠼⠁⠌⠼⠃⠠⠉⠇⠆⠀⠶⠰⠛⠶⠀⠒⠒⠀⠝⠁⠉⠇⠀⠶⠰⠎⠶⠀⠢⠀⠼⠙⠁⠁⠂⠋⠐⠶⠅⠠⠚⠶⠂");
}

#[test]
fn chem_heat_ja() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mrow><mo>(</mo><mtext>こくえん</mtext><mo>)</mo></mrow><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mrow><mo>(</mo><mtext>きたい</mtext><mo>)</mo></mrow><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mrow><mo>(</mo><mtext>きたい</mtext><mo>)</mo></mrow><mo>+</mo><mn>394</mn><mi mathvariant="normal">kJ</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠶⠪⠩⠋⠴⠶⠀⠢⠀⠕⠆⠀⠶⠣⠕⠃⠶⠀⠒⠒⠀⠉⠕⠆⠀⠶⠣⠕⠃⠶⠀⠢⠀⠼⠉⠊⠙⠐⠶⠅⠠⠚⠶⠂");
}

#[test]
fn chem_heat_ja_leaf() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mtext>（こくえん）</mtext><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠶⠪⠩⠋⠴⠶⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆");
}

#[test]
fn chem_aq() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mi mathvariant="normal">aq</mi><mo>=</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mrow><mo>(</mo><mi mathvariant="normal">aq</mi><mo>)</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠎⠕⠲⠀⠢⠀⠰⠁⠟⠀⠒⠒⠀⠓⠆⠎⠕⠲⠀⠶⠰⠁⠟⠶");
}

#[test]
fn chem_gas() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Mg</mi><mo>+</mo><mn>2</mn><mi mathvariant="normal">H</mi><mi mathvariant="normal">Cl</mi><mo>→</mo><mi mathvariant="normal">Mg</mi><msub><mi mathvariant="normal">Cl</mi><mn>2</mn></msub><mo>+</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>↑</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠍⠛⠀⠢⠀⠼⠃⠠⠓⠉⠇⠀⠒⠕⠀⠍⠛⠉⠇⠆⠀⠢⠀⠓⠆⠼");
}

#[test]
fn chem_precipitate() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><msup><mi mathvariant="normal">Ag</mi><mo>+</mo></msup><mo>+</mo><msup><mi mathvariant="normal">Cl</mi><mo>−</mo></msup><mo>→</mo><mi mathvariant="normal">Ag</mi><mi mathvariant="normal">Cl</mi><mo>↓</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠁⠛⠄⠢⠀⠢⠀⠉⠇⠄⠔⠀⠒⠕⠀⠁⠛⠉⠇⠹");
}

#[test]
fn chem_kana() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-equation"><mtext>すいそ</mtext><mo>+</mo><mtext>さんそ</mtext><mo>→</mo><mtext>みず</mtext></math>"#;
    return test_braille("Japanese", expr, "⠰⠶⠹⠃⠺⠶⠀⠢⠀⠶⠱⠴⠺⠶⠀⠒⠕⠀⠶⠷⠐⠹⠶");
}

#[test]
fn chem_methanol() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mo>-</mo><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠓⠒⠈⠕⠓");
}

#[test]
fn chem_ethylene() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠓⠆⠘⠉⠓⠆");
}

#[test]
fn chem_ethylene_bonds() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>-</mo><mi mathvariant="normal">C</mi><mo>=</mo><mi mathvariant="normal">C</mi><mo>-</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠈⠉⠘⠉⠈⠓⠆");
}

#[test]
fn chem_acetylene() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">H</mi><mo>-</mo><mi mathvariant="normal">C</mi><mo>≡</mo><mi mathvariant="normal">C</mi><mo>-</mo><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠈⠉⠸⠉⠈⠓");
}

#[test]
fn chem_reaction() -> Result<()> {
    // overview
    let expr = r#"<math intent=":chemical-equation"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mi mathvariant="normal">Ba</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">OH</mi><mo>)</mo></mrow><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">Ba</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>+</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠎⠕⠲⠀⠢⠀⠃⠁⠣⠕⠓⠜⠆⠀⠒⠕⠀⠃⠁⠎⠕⠲⠀⠢⠀⠼⠃⠠⠓⠆⠕");
}

#[test]
fn chem_c14o2() -> Result<()> {
    // The sources have no example of an element after a mass number. A capital sign keeps it from being read as a digit.
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">C</mi><mprescripts/><none/><mn>14</mn></mmultiscripts><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠼⠁⠙⠠⠕⠆");
}

#[test]
fn chem_ethene_h2() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>+</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠓⠆⠘⠉⠓⠆⠀⠢⠀⠓⠆⠀⠒⠕⠀⠉⠓⠒⠉⠓⠒");
}

#[test]
fn chem_auto_water() -> Result<()> {
    // overview
    let expr = r#"<math><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠼⠃⠠⠓⠆⠀⠢⠀⠕⠆⠀⠒⠕⠀⠼⠃⠠⠓⠆⠕");
}

#[test]
fn chem_auto_caco3() -> Result<()> {
    // course
    let expr = r#"<math><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>3</mn></msub><mo>→</mo><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">O</mi><mo>+</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠉⠕⠒⠀⠒⠕⠀⠉⠁⠕⠀⠢⠀⠉⠕⠆");
}

#[test]
fn chem_delta_h() -> Result<()> {
    // The sources only have the older form, without ΔH.
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mtext> </mtext><mi mathvariant="normal">Δ</mi><mi>H</mi><mo>=</mo><mo>−</mo><mn>394</mn><mtext> kJ</mtext></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆⠀⠨⠙⠠⠓⠀⠒⠒⠀⠔⠼⠉⠊⠙⠐⠶⠅⠠⠚⠶⠂");
}

#[test]
fn chem_arrow_words() -> Result<()> {
    // Transcribers draw an arrow that has words above it. In a linear form, the words follow the arrow.
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>3</mn></msub><mover><mo>→</mo><mtext>かねつ</mtext></mover><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">O</mi><mo>+</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠉⠕⠒⠀⠒⠕⠀⠶⠡⠏⠝⠶⠀⠉⠁⠕⠀⠢⠀⠉⠕⠆");
}

#[test]
fn chem_k3fecn6() -> Result<()> {
    // 2019 changes
    let expr = r#"<math intent=":chemical-formula"><msub><mi mathvariant="normal">K</mi><mn>3</mn></msub><mrow><mo>[</mo><mi mathvariant="normal">Fe</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">N</mi><mo>)</mo></mrow><mn>6</mn></msub><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠒⠠⠷⠋⠑⠣⠉⠝⠜⠖⠾⠄");
}

#[test]
fn chem_rate() -> Result<()> {
    // course
    let expr = r#"<math><mi>v</mi><mo>=</mo><mi>k</mi><mo>[</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>]</mo><mo>[</mo><msub><mi mathvariant="normal">I</mi><mn>2</mn></msub><mo>]</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠧⠒⠒⠅⠠⠷⠓⠆⠾⠄⠠⠷⠊⠆⠾⠄");
}

#[test]
fn chem_water_constant() -> Result<()> {
    // course
    let expr = r#"<math><msub><mi>K</mi><mi>w</mi></msub><mo>=</mo><mo>[</mo><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>]</mo><mo>[</mo><msup><mi mathvariant="normal">OH</mi><mo>−</mo></msup><mo>]</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠰⠺⠒⠒⠠⠷⠓⠄⠢⠾⠄⠠⠷⠕⠓⠄⠔⠾⠄");
}

#[test]
fn chem_acid_constant() -> Result<()> {
    // course
    let expr = r#"<math><msub><mi>K</mi><mi>a</mi></msub><mo>=</mo><mfrac><mrow><mo>[</mo><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>]</mo><mo>[</mo><msup><mi mathvariant="normal">A</mi><mo>−</mo></msup><mo>]</mo></mrow><mrow><mo>[</mo><mi mathvariant="normal">HA</mi><mo>]</mo></mrow></mfrac></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠰⠁⠒⠒⠷⠠⠷⠓⠄⠢⠾⠄⠠⠷⠁⠄⠔⠾⠄⠌⠠⠷⠓⠁⠾⠄⠾");
}

#[test]
fn chem_ph() -> Result<()> {
    // course
    let expr = r#"<math><mi>pH</mi><mo>=</mo><mo>−</mo><mi>log</mi><mo>[</mo><msup><mi mathvariant="normal">H</mi><mo>+</mo></msup><mo>]</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠏⠠⠓⠒⠒⠔⠇⠕⠛⠠⠷⠓⠄⠢⠾⠄");
}

#[test]
fn chem_squared() -> Result<()> {
    // course
    let expr = r#"<math><mi>K</mi><mo>=</mo><msup><mrow><mo>[</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mo>]</mo></mrow><mn>2</mn></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠒⠒⠠⠷⠝⠓⠒⠾⠄⠣");
}

#[test]
fn chem_table() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mtable><mtr><mtd><mi mathvariant="normal">Zn</mi></mtd><mtd><mo>→</mo></mtd><mtd><msup><mi mathvariant="normal">Zn</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>+</mo><mn>2</mn><msup><mi mathvariant="normal">e</mi><mo>−</mo></msup></mtd></mtr><mtr><mtd><msup><mi mathvariant="normal">Cu</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>+</mo><mn>2</mn><msup><mi mathvariant="normal">e</mi><mo>−</mo></msup></mtd><mtd><mo>→</mo></mtd><mtd><mi mathvariant="normal">Cu</mi></mtd></mtr></mtable></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠵⠝⠀⠒⠕⠀⠵⠝⠄⠢⠢⠀⠢⠀⠼⠃⠰⠑⠄⠔⠀⠀⠰⠠⠉⠥⠄⠢⠢⠀⠢⠀⠼⠃⠰⠑⠄⠔⠀⠒⠕⠀⠉⠥");
}

#[test]
fn chem_mhchem() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">S</mi><mmultiscripts><mi mathvariant="normal">O</mi><mn>4</mn><mrow><mn>2</mn><mo>−</mo></mrow></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠎⠕⠲⠄⠔⠔");
}

#[test]
fn chem_oxidation_number() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mmultiscripts><mi mathvariant="normal">Fe</mi><none/><mi mathvariant="normal">III</mi></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠋⠑⠄⠰⠠⠠⠊⠊⠊");
}

#[test]
fn chem_two_signs() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">O</mi><mrow><mo>−</mo><mo>−</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠕⠄⠔⠔");
}

#[test]
fn chem_state_in_subscript() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mrow><mn>3</mn><mrow><mo>(</mo><mi mathvariant="normal">s</mi><mo>)</mo></mrow></mrow></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠉⠕⠒⠀⠶⠰⠎⠶");
}

#[test]
fn chem_precipitate_first() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Ca</mi><mo>+</mo><mi mathvariant="normal">C</mi><mo>→</mo><mn>2</mn><mi mathvariant="normal">Ca</mi><mo>↓</mo><mo>+</mo><mn>2</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠀⠢⠀⠉⠀⠒⠕⠀⠼⠃⠠⠉⠁⠹⠀⠢⠀⠼⠃⠠⠓⠆⠕");
}

#[test]
fn chem_elements_in_text() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mn>2</mn><mtext>Na</mtext><mo>+</mo><msub><mi mathvariant="normal">Cl</mi><mn>2</mn></msub><mo>→</mo><mn>2</mn><mtext>Na</mtext><mtext>Cl</mtext></math>"#;
    return test_braille("Japanese", expr, "⠼⠃⠠⠝⠁⠀⠢⠀⠉⠇⠆⠀⠒⠕⠀⠼⠃⠠⠝⠁⠉⠇");
}

#[test]
fn chem_amine() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">R</mi><mi mathvariant="normal">N</mi><mmultiscripts><mi mathvariant="normal">H</mi><mn>2</mn><none/></mmultiscripts><mo>+</mo><mi mathvariant="normal">R</mi><mi mathvariant="normal">Cl</mi><mo>→</mo><mi mathvariant="normal">Q</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠗⠝⠓⠆⠀⠢⠀⠠⠗⠉⠇⠀⠒⠕⠀⠠⠟");
}

#[test]
fn chem_math_interval() -> Result<()> {
    // course
    let expr = r#"<math><mo>[</mo><msub><mi>A</mi><mn>1</mn></msub><mo>,</mo><msub><mi>A</mi><mn>2</mn></msub><mo>]</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠁⠠⠂⠂⠀⠠⠁⠠⠆⠾⠄");
}

#[test]
fn chem_math_bracket() -> Result<()> {
    // course
    let expr = r#"<math><mo>[</mo><mi>A</mi><mo>+</mo><mi>B</mi><mo>]</mo><mi>C</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠁⠢⠠⠃⠾⠄⠠⠉");
}

#[test]
fn chem_math_gauss() -> Result<()> {
    // course
    let expr = r#"<math><mo>[</mo><msub><mi>A</mi><mn>1</mn></msub><mo>]</mo><mo>=</mo><mn>3</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠁⠠⠂⠾⠄⠒⠒⠼⠉");
}

#[test]
fn chem_math_reals() -> Result<()> {
    // course
    let expr = r#"<math><mi>x</mi><mo>∈</mo><msup><mi>R</mi><mo>+</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠭⠖⠠⠗⠘⠢");
}

#[test]
fn chem_math_vri() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>V</mi><mo>=</mo><mi>R</mi><mi>I</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠧⠒⠒⠠⠗⠠⠊");
}

#[test]
fn chem_math_sq() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><msup><mi>x</mi><mn>2</mn></msup><mo>+</mo><mn>1</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠭⠣⠢⠼⠁");
}

#[test]
fn chem_endothermic() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><msub><mi mathvariant="normal">N</mi><mn>2</mn></msub><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>=</mo><mn>2</mn><mi mathvariant="normal">N</mi><mi mathvariant="normal">O</mi><mo>−</mo><mn>181</mn><mi mathvariant="normal">kJ</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠆⠀⠢⠀⠕⠆⠀⠒⠒⠀⠼⠃⠠⠝⠕⠀⠔⠀⠼⠁⠓⠁⠐⠶⠅⠠⠚⠶⠂");
}

#[test]
fn chem_endothermic_q() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>−</mo><mi>Q</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠕⠆⠀⠒⠒⠀⠝⠕⠆⠀⠔⠀⠠⠟");
}

#[test]
fn chem_endothermic_without_unit() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>=</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi><mo>+</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>−</mo><mn>131</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠓⠆⠕⠀⠒⠒⠀⠉⠕⠀⠢⠀⠓⠆⠀⠔⠀⠼⠁⠉⠁");
}

#[test]
fn chem_hydrate_letter() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>⋅</mo><mi>n</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠎⠕⠲⠐⠝⠠⠓⠆⠕");
}

#[test]
fn chem_coefficient_letter() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi>n</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>→</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠝⠠⠓⠆⠕⠀⠒⠕⠀⠓⠆");
}

#[test]
fn chem_coefficient_number_and_letter() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mn>2</mn><mi>n</mi><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>→</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠼⠃⠝⠠⠓⠆⠕⠀⠒⠕⠀⠓⠆");
}

#[test]
fn chem_coefficient_in_parentheses() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mrow><mo>(</mo><mi>n</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi><mo>→</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠣⠝⠀⠢⠀⠼⠁⠜⠠⠓⠆⠕⠀⠒⠕⠀⠓⠆");
}

#[test]
fn chem_coefficient_fraction_with_letter() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mfrac><mi>x</mi><mn>2</mn></mfrac><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠷⠭⠌⠼⠃⠾⠠⠕⠆⠀⠒⠕⠀⠕⠆");
}

#[test]
fn chem_hydrate_half() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>⋅</mo><mfrac><mn>1</mn><mn>2</mn></mfrac><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠎⠕⠲⠐⠼⠁⠌⠼⠃⠠⠓⠆⠕");
}

#[test]
fn chem_dot_japanese() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>・</mo><mn>5</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠎⠕⠲⠐⠼⠑⠠⠓⠆⠕");
}

#[test]
fn chem_dot_japanese_in_text() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mtext>・</mtext><mn>5</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠎⠕⠲⠐⠼⠑⠠⠓⠆⠕");
}

#[test]
fn chem_dot_middle() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mo>·</mo><mn>5</mn><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠎⠕⠲⠐⠼⠑⠠⠓⠆⠕");
}

#[test]
fn chem_dot_between_groups() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mo>・</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠓⠒⠐⠉⠕⠕⠓");
}

#[test]
fn chem_hydrogen_bond() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">H</mi><mo>⋯</mo><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠈⠈⠕");
}

#[test]
fn chem_neutral_pion() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">π</mi><mn>0</mn></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠈⠏⠄⠼⠚");
}

#[test]
fn chem_bare_neutron() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mmultiscripts><mi mathvariant="normal">Li</mi><mprescripts/><mn>3</mn><mn>6</mn></mmultiscripts><mo>+</mo><mi>n</mi><mo>→</mo><mmultiscripts><mi mathvariant="normal">He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠇⠊⠼⠒⠋⠀⠢⠀⠰⠝⠀⠒⠕⠀⠓⠑⠼⠆⠙");
}

#[test]
fn chem_bare_alpha_and_gamma() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mmultiscripts><mi mathvariant="normal">Li</mi><mprescripts/><mn>3</mn><mn>6</mn></mmultiscripts><mo>+</mo><mi>α</mi><mo>→</mo><mmultiscripts><mi mathvariant="normal">He</mi><mprescripts/><mn>2</mn><mn>4</mn></mmultiscripts><mo>+</mo><mi>γ</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠇⠊⠼⠒⠋⠀⠢⠀⠰⠈⠁⠀⠒⠕⠀⠓⠑⠼⠆⠙⠀⠢⠀⠰⠈⠛");
}

#[test]
fn chem_math_positive_part() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>E</mi><mrow><mo>[</mo><msup><mi>X</mi><mo>+</mo></msup><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠑⠠⠷⠠⠭⠘⠢⠾⠄");
}

#[test]
fn chem_math_expected_value() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>E</mi><mrow><mo>[</mo><msub><mi>N</mi><mn>1</mn></msub><mo>]</mo></mrow><mo>=</mo><mn>2</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠑⠠⠷⠠⠝⠠⠂⠾⠄⠒⠒⠼⠃");
}

#[test]
fn chem_math_columns() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mrow><mo>[</mo><msub><mi>C</mi><mn>1</mn></msub><msub><mi>C</mi><mn>2</mn></msub><msub><mi>C</mi><mn>3</mn></msub><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠉⠠⠂⠠⠉⠠⠆⠠⠉⠠⠒⠾⠄");
}

#[test]
fn chem_math_gauss_element_letter() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mrow><mo>[</mo><msub><mi>C</mi><mn>1</mn></msub><mo>]</mo></mrow><mo>=</mo><mn>3</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠉⠠⠂⠾⠄⠒⠒⠼⠉");
}

#[test]
fn chem_math_line_segments() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>B</mi><mi>C</mi><mo>=</mo><mi>C</mi><mi>H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠃⠠⠉⠒⠒⠠⠉⠠⠓");
}

#[test]
fn chem_math_line_segment_sum() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>O</mi><mi>C</mi><mo>=</mo><mi>O</mi><mi>B</mi><mo>+</mo><mi>B</mi><mi>C</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠕⠠⠉⠒⠒⠠⠕⠠⠃⠢⠠⠃⠠⠉");
}

#[test]
fn chem_math_angle() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mo>∠</mo><mi mathvariant="normal">C</mi><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠹⠠⠠⠉⠕⠓");
}

#[test]
fn chem_math_line_segment_co() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>C</mi><mi>O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠠⠕");
}

#[test]
fn chem_rate_of_general_reaction() -> Result<()> {
    // course
    let expr = r#"<math><mi>v</mi><mo>=</mo><mi>k</mi><mrow><mo>[</mo><mi mathvariant="normal">A</mi><mo>]</mo></mrow><mrow><mo>[</mo><mi mathvariant="normal">B</mi><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠧⠒⠒⠅⠠⠷⠠⠁⠾⠄⠠⠷⠠⠃⠾⠄");
}

#[test]
fn chem_constant_of_general_reaction() -> Result<()> {
    // course
    let expr = r#"<math><mi>K</mi><mo>=</mo><mfrac><mrow><mrow><mo>[</mo><mi mathvariant="normal">C</mi><mo>]</mo></mrow><mrow><mo>[</mo><mi mathvariant="normal">D</mi><mo>]</mo></mrow></mrow><mrow><mrow><mo>[</mo><mi mathvariant="normal">A</mi><mo>]</mo></mrow><mrow><mo>[</mo><mi mathvariant="normal">B</mi><mo>]</mo></mrow></mrow></mfrac></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠒⠒⠷⠠⠷⠠⠉⠾⠄⠠⠷⠠⠙⠾⠄⠌⠠⠷⠠⠁⠾⠄⠠⠷⠠⠃⠾⠄⠾");
}

#[test]
fn chem_general_reaction() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mn>2</mn><mi mathvariant="normal">A</mi><mo>→</mo><mi mathvariant="normal">B</mi></math>"#;
    return test_braille("Japanese", expr, "⠼⠃⠠⠁⠀⠒⠕⠀⠃");
}

#[test]
fn chem_concentration_of_complex_ion() -> Result<()> {
    // course
    let expr = r#"<math><mrow><mo>[</mo><msup><mrow><mo>[</mo><mi mathvariant="normal">Cu</mi><msub><mrow><mo>(</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>3</mn></msub><mo>)</mo></mrow><mn>4</mn></msub><mo>]</mo></mrow><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>]</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠠⠷⠉⠥⠣⠝⠓⠒⠜⠲⠾⠄⠄⠢⠢⠾⠄");
}

#[test]
fn chem_charge_en_dash() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Cl</mi><msubsup><mi mathvariant="normal">O</mi><mn>4</mn><mo>–</mo></msubsup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠇⠕⠲⠄⠔");
}

#[test]
fn chem_charge_full_width() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msubsup><mi mathvariant="normal">SO</mi><mn>4</mn><mn>2－</mn></msubsup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠎⠕⠲⠄⠔⠔");
}

#[test]
fn chem_charge_full_width_sign() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">Al</mi><mrow><mn>3</mn><mo>＋</mo></mrow></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠁⠇⠄⠢⠢⠢");
}

#[test]
fn chem_count_with_other_superscript() -> Result<()> {
    // an excited state, which the sources don't have
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">S</mi><msubsup><mi mathvariant="normal">O</mi><mn>4</mn><mo>*</mo></msubsup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠎⠕⠲⠘⠡");
}

#[test]
fn chem_name_in_latin_letters() -> Result<()> {
    // The sources only have names in kana. This is written like the state "(s)".
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mrow><mo>(</mo><mtext>graphite</mtext><mo>)</mo></mrow><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠶⠰⠛⠗⠁⠏⠓⠊⠞⠑⠶⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆");
}

#[test]
fn chem_name_in_latin_letters_one_leaf() -> Result<()> {
    // The sources only have names in kana. This is written like the state "(s)".
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mtext>(graphite)</mtext><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠶⠰⠛⠗⠁⠏⠓⠊⠞⠑⠶⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆");
}

#[test]
fn chem_delta_h_one_leaf() -> Result<()> {
    // The sources only have the older form, without ΔH.
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>→</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mi>ΔH</mi><mo>=</mo><mn>5</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠕⠀⠉⠕⠆⠀⠨⠙⠠⠓⠀⠒⠒⠀⠼⠑");
}

#[test]
fn chem_heat_per_mole() -> Result<()> {
    // The sources only have "kJ/mol".
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>+</mo><mn>394</mn><mi mathvariant="normal">kJ</mi><msup><mi mathvariant="normal">mol</mi><mn>-1</mn></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠒⠀⠉⠕⠆⠀⠢⠀⠼⠉⠊⠙⠐⠶⠅⠠⠚⠄⠍⠕⠇⠱⠶⠂");
}

#[test]
fn chem_label_isotope() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mrow/><mo>*</mo></msup><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠣⠉⠜⠕⠆");
}

#[test]
fn chem_label_asymmetric_carbon() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">H</mi><msup><mi mathvariant="normal">C</mi><mo>*</mo></msup><mi mathvariant="normal">O</mi><mi mathvariant="normal">H</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠣⠉⠜⠕⠓");
}

#[test]
fn chem_battery() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mo>(</mo><mo>−</mo><mo>)</mo><mi mathvariant="normal">Zn</mi><mo>|</mo><mi mathvariant="normal">N</mi><msub><mi mathvariant="normal">H</mi><mn>4</mn></msub><mi mathvariant="normal">Cl</mi><mtext>ほうわ ようえき</mtext><mo>|</mo><mi mathvariant="normal">Mn</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>,</mo><mi mathvariant="normal">C</mi><mo>(</mo><mo>+</mo><mo>)</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠦⠔⠴⠀⠠⠵⠝⠀⠸⠀⠠⠝⠓⠲⠉⠇⠀⠶⠮⠒⠄⠀⠜⠒⠋⠣⠶⠀⠸⠀⠠⠍⠝⠕⠆⠀⠠⠉⠀⠦⠢⠴");
}

#[test]
fn chem_battery_sulfuric_acid() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mo>(</mo><mo>−</mo><mo>)</mo><mi mathvariant="normal">Zn</mi><mo>|</mo><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub><mi mathvariant="normal">aq</mi><mo>|</mo><mi mathvariant="normal">Cu</mi><mo>(</mo><mo>+</mo><mo>)</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠦⠔⠴⠀⠠⠵⠝⠀⠸⠀⠠⠓⠆⠎⠕⠲⠀⠶⠰⠁⠟⠶⠀⠸⠀⠠⠉⠥⠀⠦⠢⠴");
}

#[test]
fn chem_salt_bridge() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">Zn</mi><mo>|</mo><msup><mi mathvariant="normal">Zn</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>‖</mo><msup><mi mathvariant="normal">Cu</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>|</mo><mi mathvariant="normal">Cu</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠵⠝⠀⠸⠀⠠⠵⠝⠄⠢⠢⠀⠸⠇⠀⠠⠉⠥⠄⠢⠢⠀⠸⠀⠠⠉⠥");
}

#[test]
fn chem_salt_bridge_two_lines() -> Result<()> {
    // course
    let expr = r#"<math><mi mathvariant="normal">Zn</mi><mo>|</mo><msup><mi mathvariant="normal">Zn</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>|</mo><mo>|</mo><msup><mi mathvariant="normal">Cu</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>|</mo><mi mathvariant="normal">Cu</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠵⠝⠀⠸⠀⠠⠵⠝⠄⠢⠢⠀⠸⠇⠀⠠⠉⠥⠄⠢⠢⠀⠸⠀⠠⠉⠥");
}

#[test]
fn chem_salt_bridge_parallel() -> Result<()> {
    // course
    let expr = r#"<math><mi mathvariant="normal">Zn</mi><mo>|</mo><msup><mi mathvariant="normal">Zn</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>∥</mo><msup><mi mathvariant="normal">Cu</mi><mrow><mn>2</mn><mo>+</mo></mrow></msup><mo>|</mo><mi mathvariant="normal">Cu</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠵⠝⠀⠸⠀⠠⠵⠝⠄⠢⠢⠀⠸⠇⠀⠠⠉⠥⠄⠢⠢⠀⠸⠀⠠⠉⠥");
}

#[test]
fn chem_heat_parentheses_per_mole() -> Result<()> {
    // The unit bracket is closed.
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>+</mo><mn>394</mn><mrow><mo>(</mo><mi mathvariant="normal">kJ</mi><mo>)</mo></mrow><msup><mi mathvariant="normal">mol</mi><mn>-1</mn></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠒⠀⠉⠕⠆⠀⠢⠀⠼⠉⠊⠙⠐⠶⠅⠠⠚⠶⠂⠰⠍⠕⠇⠱");
}

#[test]
fn chem_math_absolute_value() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mo>|</mo><mi>C</mi><mo>|</mo><mo>=</mo><mo>|</mo><mi>H</mi><mo>|</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠳⠠⠉⠳⠒⠒⠳⠠⠓⠳");
}

#[test]
fn chem_math_absolute_value_scripts() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mo>|</mo><msub><mi>C</mi><mn>1</mn></msub><mo>+</mo><msub><mi>C</mi><mn>2</mn></msub><mo>|</mo></math>"#;
    return test_braille("Japanese", expr, "⠰⠳⠠⠉⠠⠂⠢⠠⠉⠠⠆⠳");
}

#[test]
fn chem_math_parallel() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi mathvariant="normal">B</mi><mi mathvariant="normal">C</mi><mo>∥</mo><mi mathvariant="normal">N</mi><mi mathvariant="normal">O</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠠⠃⠉⠰⠆⠠⠠⠝⠕");
}

#[test]
fn chem_math_divides() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>H</mi><mo>|</mo><mi>C</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠸⠀⠠⠉");
}

#[test]
fn chem_math_conditional() -> Result<()> {
    // Not chemistry
    let expr = r#"<math><mi>P</mi><mrow><mo>(</mo><mi>B</mi><mo>|</mo><mi>C</mi><mo>)</mo></mrow></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠏⠦⠠⠃⠸⠀⠠⠉⠴");
}

#[test]
fn chem_oxidation_number_one() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">Cu</mi><mi mathvariant="normal">I</mi></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠥⠄⠰⠠⠊");
}

#[test]
fn chem_oxidation_number_five() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><msup><mi mathvariant="normal">N</mi><mi mathvariant="normal">V</mi></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠄⠰⠠⠧");
}

#[test]
fn chem_iodide() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">K</mi><mi mathvariant="normal">I</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠅⠊");
}

#[test]
fn chem_heat_other_exponent() -> Result<()> {
    // The unit bracket is closed.
    let expr = r#"<math intent=":chemical-equation"><mi mathvariant="normal">C</mi><mo>+</mo><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>=</mo><mi mathvariant="normal">C</mi><msub><mi mathvariant="normal">O</mi><mn>2</mn></msub><mo>+</mo><mn>394</mn><mi mathvariant="normal">kJ</mi><msup><mi mathvariant="normal">mol</mi><mn>2</mn></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠀⠢⠀⠕⠆⠀⠒⠒⠀⠉⠕⠆⠀⠢⠀⠼⠉⠊⠙⠐⠶⠅⠠⠚⠶⠂⠰⠍⠕⠇⠣");
}

#[test]
fn chem_marked_unit() -> Result<()> {
    // The author marked the unit.
    let expr = r#"<math intent=":chemical-equation"><msub><mi mathvariant="normal">H</mi><mn>2</mn></msub><mo>+</mo><mn>300</mn><mi mathvariant="normal" class="MathML-unit">K</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠀⠢⠀⠼⠉⠚⠚⠰⠠⠅");
}

#[test]
fn chem_group_in_text() -> Result<()> {
    // overview, as in "Ca(OH)₂"
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><msub><mtext>(OH)</mtext><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠣⠕⠓⠜⠆");
}

#[test]
fn chem_group_in_text_with_count() -> Result<()> {
    // overview, as in "(NH₄)₂SO₄"
    let expr = r#"<math intent=":chemical-formula"><msub><mtext>(NH4)</mtext><mn>2</mn></msub><mi mathvariant="normal">S</mi><msub><mi mathvariant="normal">O</mi><mn>4</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠣⠝⠓⠲⠜⠆⠎⠕⠲");
}

#[test]
fn chem_group_with_text_leaf() -> Result<()> {
    // overview, as in "Ca(OH)₂"
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><msub><mrow><mo>(</mo><mtext>OH</mtext><mo>)</mo></mrow><mn>2</mn></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠣⠕⠓⠜⠆");
}

#[test]
fn chem_count_and_state_postscript() -> Result<()> {
    // course
    let expr = r#"<math intent=":chemical-formula"><mi mathvariant="normal">Ca</mi><mi mathvariant="normal">C</mi><mmultiscripts><mi mathvariant="normal">O</mi><mrow><mn>3</mn><mrow><mo>(</mo><mi mathvariant="normal">s</mi><mo>)</mo></mrow></mrow><none/></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠉⠁⠉⠕⠒⠀⠶⠰⠎⠶");
}

#[test]
fn chem_formula_in_parentheses() -> Result<()> {
    // the capital sign keeps it apart from "m(nacl)=5"
    let expr = r#"<math><mi>m</mi><mrow><mo>(</mo><mi>Na</mi><mi>Cl</mi><mo>)</mo></mrow><mo>=</mo><mn>5</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠍⠦⠠⠝⠁⠉⠇⠴⠒⠒⠼⠑");
}

#[test]
fn chem_formula_in_subscript() -> Result<()> {
    // a formula inside of other math
    let expr = r#"<math><msub><mi>M</mi><mrow><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi></mrow></msub><mo>=</mo><mn>18</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠍⠰⠦⠠⠓⠆⠕⠴⠒⠒⠼⠁⠓");
}

#[test]
fn chem_formula_in_square_brackets_in_math() -> Result<()> {
    // course: no capital sign, as in "v=k[H₂][I₂]"
    let expr = r#"<math><mrow><mo>[</mo><mi>Na</mi><mi>Cl</mi><mo>]</mo></mrow><mo>=</mo><mn>1</mn></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠷⠝⠁⠉⠇⠾⠄⠒⠒⠼⠁");
}

#[test]
fn chem_formulas_with_semicolons() -> Result<()> {
    // the sign for a semicolon would look like a number of atoms
    let expr = r#"<math><msub><mi>H</mi><mn>2</mn></msub><mi>O</mi><mo>;</mo><mi>C</mi><msub><mi>O</mi><mn>2</mn></msub><mo>;</mo><mi>x</mi></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠆⠕⠀⠰⠠⠉⠕⠆⠀⠰⠭");
}

#[test]
fn chem_general_formula_nox() -> Result<()> {
    // course
    let expr = r#"<math><mi>N</mi><msub><mi>O</mi><mi>x</mi></msub></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠕⠰⠭");
}

#[test]
fn chem_oxidation_numbers_one() -> Result<()> {
    // course: as ordinary Roman numerals; "I" isn't iodine
    let expr = r#"<math><mover><mi>H</mi><mi>I</mi></mover><mover><mi>Cl</mi><mrow><mo>-</mo><mi>I</mi></mrow></mover></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠘⠠⠊⠉⠇⠘⠦⠔⠠⠊⠴");
}

#[test]
fn chem_oxidation_number_minus_two() -> Result<()> {
    // the minus sign isn't a bond
    let expr = r#"<math intent=":chemical-formula"><mover><mi>H</mi><mi>I</mi></mover><mover><mi>Cl</mi><mi>I</mi></mover><mover><mi>O</mi><mrow><mo>-</mo><mi>II</mi></mrow></mover></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠓⠘⠠⠊⠉⠇⠘⠠⠊⠕⠘⠦⠔⠠⠠⠊⠊⠴");
}

#[test]
fn chem_neutron_decay() -> Result<()> {
    // course: spaces around signs in a reaction. "−1" is grouped as in "x₋₁".
    let expr = r#"<math><mmultiscripts><mi>n</mi><mprescripts/><mn>0</mn><mn>1</mn></mmultiscripts><mo>→</mo><mmultiscripts><mi>p</mi><mprescripts/><mn>1</mn><mn>1</mn></mmultiscripts><mo>+</mo><mmultiscripts><mi>e</mi><mprescripts/><mrow><mo>−</mo><mn>1</mn></mrow><mn>0</mn></mmultiscripts></math>"#;
    return test_braille("Japanese", expr, "⠰⠝⠼⠴⠁⠀⠒⠕⠀⠰⠏⠼⠂⠁⠀⠢⠀⠰⠑⠰⠦⠔⠼⠁⠴⠘⠼⠚");
}

#[test]
fn chem_electron_after_nuclide() -> Result<()> {
    // course
    let expr = r#"<math><mmultiscripts><mi>Na</mi><mprescripts/><mn>11</mn><none/></mmultiscripts><mo>→</mo><mmultiscripts><mi>Mg</mi><mprescripts/><mn>12</mn><none/></mmultiscripts><mo>+</mo><msup><mi>e</mi><mo>-</mo></msup></math>"#;
    return test_braille("Japanese", expr, "⠰⠠⠝⠁⠼⠂⠂⠀⠒⠕⠀⠍⠛⠼⠂⠆⠀⠢⠀⠰⠑⠄⠔");
}
