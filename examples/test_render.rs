use typst_png::compile;

fn main() {
    let data: &str = r#"#let n = 2.5fr
#set page(width: 75cm, height: 20cm, margin: 1cm)
#set text(size: 25pt)

#columns(2, gutter: 20pt, {
  align(center, block(radius: 8pt, stroke: 1pt + blue, clip: true,
    table(
      columns: (n, n, n, n, n, n, n), // Added seventh 'n'
      rows: (n, n, n, n, n),
      align: center + horizon,
      table.header(table.cell(colspan: 7)[*Team 1*]), // Updated to 7
      [-], [*Player*], [*K/D/A*], [*Score*], [*Damage*], [*Obj*], [*Acc (%)*],
      [1], [Test], [40/31/27], [6080], [5114], [440], [24%],
      [2], [User2], [22/15/10], [3200], [2800], [120], [18%],
      [3], [User3], [22/15/10], [3200], [2500], [120], [21%],
      [4], [User4], [22/15/10], [3200], [3100], [120], [26%],
    )
  ))
  
  colbreak()
  
  align(center, block(radius: 8pt, stroke: 1pt + red, clip: true,
    table(
      columns: (n, n, n, n, n, n, n), // Added seventh 'n'
      rows: (n, n, n, n, n),
      align: center + horizon,
      table.header(table.cell(colspan: 7)[*Team 2*]), // Updated to 7
      [-], [*Player*], [*K/D/A*], [*Score*], [*Damage*], [*Obj*], [*Acc (%)*],
      [1], [Enemy1], [15/30/5], [2100], [1900], [50], [12%],
      [2], [Enemy2], [28/22/18], [4500], [4100], [310], [28%],
      [3], [Enemy3], [28/22/18], [4500], [4200], [310], [25%],
      [4], [Enemy4], [28/22/18], [4500], [3800], [310], [21%],
    )
  ))
})
"#;
    const FONT_ROBOTO: &[u8] = include_bytes!("../resource/RobotoMono-Medium.ttf");

    let my_code = data.to_string();
    let fonts = vec![FONT_ROBOTO.to_vec()];

    match compile(my_code, fonts) {
        Ok(png_bytes) => {
            std::fs::write("output.png", png_bytes).expect("Failed to write file");
            println!("Success! Created output.png");
        }
        Err(e) => {
            eprintln!("Compilation failed:\n{}", e);
            std::process::exit(1);
        }
    }
}
