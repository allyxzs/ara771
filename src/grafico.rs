// Gráfico determinístico: rosa dos ventos com a agulha desviada da demo.
use crate::nucleo::relatorio_demo;

pub fn grafico_svg() -> String {
    let r = relatorio_demo();
    let (cx, cy, raio) = (360.0f64, 205.0f64, 118.0f64);
    let ang = (r.desvio_graus as f64).to_radians();
    let (px, py) = (cx + raio * ang.sin(), cy - raio * ang.cos());
    let (qx, qy) = (cx - raio * 0.72 * ang.sin(), cy + raio * 0.72 * ang.cos());
    let mut p = vec![
        format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"720\" height=\"400\" viewBox=\"0 0 720 400\">"),
        "<rect width=\"720\" height=\"400\" fill=\"#101820\"/>".into(),
        "<text x=\"24\" y=\"38\" font-family=\"monospace\" font-size=\"19\" fill=\"#e6ddc4\">ARA 771 — desvio da agulha (demo)</text>".into(),
        format!("<text x=\"24\" y=\"62\" font-family=\"monospace\" font-size=\"13\" fill=\"#9db2c0\">{} desvios · críticos {} · altos {} · agulha a {}° do norte</text>",
                r.desvios.len(), r.criticos, r.altos, r.desvio_graus),
        format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{raio}\" fill=\"#16222c\" stroke=\"#c9a44a\" stroke-width=\"3\"/>"),
        format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{}\" fill=\"none\" stroke=\"#3d5568\" stroke-width=\"1\"/>", raio - 26.0),
    ];
    for (rotulo, graus) in [("N", 0.0f64), ("L", 90.0), ("S", 180.0), ("O", 270.0)] {
        let a = graus.to_radians();
        let (x, y) = (cx + (raio - 14.0) * a.sin(), cy - (raio - 14.0) * a.cos());
        let cor = if rotulo == "N" { "#d43a2e" } else { "#e6ddc4" };
        p.push(format!("<text x=\"{x:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-family=\"serif\" font-size=\"20\" fill=\"{cor}\">{rotulo}</text>", y + 7.0));
    }
    for graus in (0..360).step_by(30) {
        let a = (graus as f64).to_radians();
        let (x1, y1) = (cx + (raio - 8.0) * a.sin(), cy - (raio - 8.0) * a.cos());
        let (x2, y2) = (cx + raio * a.sin(), cy - raio * a.cos());
        p.push(format!("<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"#c9a44a\" stroke-width=\"2\"/>"));
    }
    // norte verdadeiro (tracejado) × agulha desviada
    p.push(format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{cx}\" y2=\"{}\" stroke=\"#69db7c\" stroke-width=\"2\" stroke-dasharray=\"5 5\"/>", cy - raio));
    p.push(format!("<polygon points=\"{px:.1},{py:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"#d43a2e\"/>",
                   cx - 11.0 * ang.cos(), cy - 11.0 * ang.sin(),
                   cx + 11.0 * ang.cos(), cy + 11.0 * ang.sin()));
    p.push(format!("<line x1=\"{cx}\" y1=\"{cy}\" x2=\"{qx:.1}\" y2=\"{qy:.1}\" stroke=\"#e6ddc4\" stroke-width=\"7\"/>"));
    p.push(format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"10\" fill=\"#c9a44a\"/>"));
    p.push(format!("<text x=\"360\" y=\"372\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"14\" fill=\"#9db2c0\">{}</text>", r.rumo));
    p.push("</svg>".into());
    p.join("\n") + "\n"
}
