use crate::canvas::export_function_svg;
use crate::eval::Interpreter;
use crate::model::Function;
use crate::theme::Palette;
use crate::ui::i18n::Lang;
use crate::ui::FlowApp;
use crate::CURRENT_VERSION;
#[cfg(not(target_arch = "wasm32"))]
use std::fs;

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Genera il documento HTML autonomo e stampabile (PDF / PNG 2x HD) per la funzione corrente.
pub(crate) fn build_html_report(
    func: &Function,
    title: &str,
    palette: &Palette,
    interp: Option<&Interpreter>,
    lang: Lang,
) -> String {
    let t = lang.tr();
    let svg = export_function_svg(func, palette, false);
    let mut trace_html = String::new();
    let mut console_html = String::new();

    if let Some(interp) = interp {
        if !interp.trace_log.is_empty() {
            let mut var_cols: Vec<String> = Vec::new();
            for row in &interp.trace_log {
                for (n, _) in &row.vars {
                    if !var_cols.iter().any(|c| c.eq_ignore_ascii_case(n)) {
                        var_cols.push(n.clone());
                    }
                }
            }
            trace_html.push_str(&format!(
                "<h2>{}</h2><table><thead><tr><th>{}</th><th>{}</th>",
                t.html_trace_hdr, t.html_trace_step, t.trace_col_stmt
            ));
            for col in &var_cols {
                trace_html.push_str(&format!("<th>{}</th>", escape_html(col)));
            }
            trace_html.push_str(&format!(
                "<th>{}</th></tr></thead><tbody>",
                t.trace_col_output
            ));
            for row in &interp.trace_log {
                trace_html.push_str(&format!(
                    "<tr><td>{}</td><td><code>{}</code></td>",
                    row.step,
                    escape_html(&row.stmt_text)
                ));
                for col in &var_cols {
                    let v = row
                        .vars
                        .iter()
                        .find(|(n, _)| n.eq_ignore_ascii_case(col))
                        .map(|(_, v)| v.as_str())
                        .unwrap_or("");
                    trace_html.push_str(&format!("<td>{}</td>", escape_html(v)));
                }
                trace_html.push_str(&format!("<td>{}</td></tr>", escape_html(&row.output)));
            }
            trace_html.push_str("</tbody></table>");
        }
        if !interp.console.is_empty() {
            console_html.push_str(&format!("<h2>{}</h2><pre>", t.html_console_hdr));
            for c in &interp.console {
                console_html.push_str(&escape_html(&c.text));
                console_html.push('\n');
            }
            console_html.push_str("</pre>");
        }
    }

    format!(
        r#"<!DOCTYPE html>
<html lang="{html_lang}">
<head>
<meta charset="utf-8"/>
<title>{title_esc} — FlowgoCraft</title>
<style>
  body {{ font-family: system-ui, -apple-system, sans-serif; max-width: 1000px; margin: 24px auto; padding: 0 20px; color: #1f2328; }}
  .toolbar {{ display: flex; gap: 10px; align-items: center; padding: 12px 16px; background: #f6f8fa; border: 1px solid #d0d7de; border-radius: 8px; margin-bottom: 20px; }}
  .toolbar button {{ background: #ce422b; color: #fff; border: none; border-radius: 6px; padding: 8px 14px; font-weight: 600; cursor: pointer; }}
  .toolbar button.sec {{ background: #24292f; }}
  .diagram {{ text-align: center; border: 1px solid #e1e4e8; border-radius: 8px; padding: 16px; background: #fff; overflow-x: auto; }}
  .diagram svg {{ max-width: 100%; height: auto; }}
  table {{ width: 100%; border-collapse: collapse; margin-top: 10px; font-size: 13px; }}
  th, td {{ border: 1px solid #d0d7de; padding: 5px 8px; text-align: left; }}
  th {{ background: #f6f8fa; }}
  pre {{ background: #f6f8fa; border: 1px solid #d0d7de; border-radius: 6px; padding: 12px; overflow-x: auto; }}
  @media print {{ .toolbar {{ display: none; }} body {{ margin: 0; max-width: none; }} }}
</style>
</head>
<body>
<div class="toolbar">
  <strong>FlowgoCraft v{ver}</strong>
  <button onclick="window.print()">{print_btn}</button>
  <button class="sec" onclick="downloadPng()">{png_btn}</button>
</div>
<h1>{title_esc}</h1>
<div class="diagram" id="diagram">{svg}</div>
{console_html}
{trace_html}
<script>
function downloadPng() {{
  const svg = document.querySelector('#diagram svg');
  if (!svg) return;
  const data = new XMLSerializer().serializeToString(svg);
  const blob = new Blob([data], {{ type: 'image/svg+xml;charset=utf-8' }});
  const url = URL.createObjectURL(blob);
  const img = new Image();
  img.onload = () => {{
    const scale = 2;
    const canvas = document.createElement('canvas');
    canvas.width = img.width * scale;
    canvas.height = img.height * scale;
    const ctx = canvas.getContext('2d');
    ctx.fillStyle = '#ffffff';
    ctx.fillRect(0, 0, canvas.width, canvas.height);
    ctx.scale(scale, scale);
    ctx.drawImage(img, 0, 0);
    URL.revokeObjectURL(url);
    const a = document.createElement('a');
    a.download = '{fname_esc}.png';
    a.href = canvas.toDataURL('image/png');
    a.click();
  }};
  img.src = url;
}}
</script>
</body>
</html>"#,
        html_lang = t.html_lang_attr,
        print_btn = t.html_print_btn,
        png_btn = t.html_png_btn,
        title_esc = escape_html(title),
        fname_esc = escape_html(&func.name),
        ver = CURRENT_VERSION,
        svg = svg,
        console_html = console_html,
        trace_html = trace_html
    )
}

impl FlowApp {
    pub(super) fn export_svg(&mut self) {
        let func = &self.program.functions[self.current_func];
        let default_name = format!("{}.svg", func.name);
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let t = self.lang.tr();
            if let Some(mut path) = rfd::FileDialog::new()
                .add_filter(t.filter_svg, &["svg"])
                .set_file_name(&default_name)
                .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension("svg");
                }
                let svg = export_function_svg(func, &self.palette, false);
                match fs::write(&path, svg) {
                    Ok(()) => {
                        let fname = path.file_name().unwrap_or_default().to_string_lossy();
                        self.status = self.lang.fmt_exported_svg(&fname);
                    }
                    Err(e) => self.status = self.lang.fmt_export_svg_error(&e.to_string()),
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let dir = crate::settings::mobile_projects_dir();
            let _ = fs::create_dir_all(&dir);
            let path = dir.join(&default_name);
            let svg = export_function_svg(func, &self.palette, false);
            match fs::write(&path, svg) {
                Ok(()) => self.status = self.lang.fmt_exported_svg(&default_name),
                Err(e) => self.status = self.lang.fmt_export_svg_error(&e.to_string()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let svg = export_function_svg(func, &self.palette, false);
            match crate::web_io::download_text_file(
                &default_name,
                "image/svg+xml;charset=utf-8",
                &svg,
            ) {
                Ok(()) => self.status = self.lang.fmt_exported_svg(&default_name),
                Err(e) => self.status = self.lang.fmt_export_svg_error(&e),
            }
        }
    }

    pub(super) fn export_html_report(&mut self) {
        let func = &self.program.functions[self.current_func];
        let title = if self.program.metadata.name.trim().is_empty() {
            func.name.clone()
        } else {
            self.program.metadata.name.clone()
        };
        let default_name = if self.lang.is_en() {
            format!("{}_sheet.html", func.name)
        } else {
            format!("{}_scheda.html", func.name)
        };
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            let t = self.lang.tr();
            if let Some(mut path) = rfd::FileDialog::new()
                .add_filter(t.filter_html_sheet, &["html"])
                .set_file_name(&default_name)
                .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension("html");
                }
                let html =
                    build_html_report(func, &title, &self.palette, self.interp.as_ref(), self.lang);
                match fs::write(&path, html) {
                    Ok(()) => {
                        let fname = path.file_name().unwrap_or_default().to_string_lossy();
                        self.status = self.lang.fmt_exported_html(&fname);
                    }
                    Err(e) => self.status = self.lang.fmt_export_html_error(&e.to_string()),
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let dir = crate::settings::mobile_projects_dir();
            let _ = fs::create_dir_all(&dir);
            let path = dir.join(&default_name);
            let html =
                build_html_report(func, &title, &self.palette, self.interp.as_ref(), self.lang);
            match fs::write(&path, html) {
                Ok(()) => self.status = self.lang.fmt_exported_html(&default_name),
                Err(e) => self.status = self.lang.fmt_export_html_error(&e.to_string()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let html =
                build_html_report(func, &title, &self.palette, self.interp.as_ref(), self.lang);
            match crate::web_io::download_text_file(&default_name, "text/html;charset=utf-8", &html)
            {
                Ok(()) => self.status = self.lang.fmt_exported_html(&default_name),
                Err(e) => self.status = self.lang.fmt_export_html_error(&e),
            }
        }
    }

    pub(super) fn export_trace_csv(&mut self) {
        let t = self.lang.tr();
        let Some(interp) = &self.interp else {
            self.status = t.status_trace_run_first.into();
            return;
        };
        let csv = interp.trace_to_csv();
        let default_name = if self.lang.is_en() {
            format!(
                "{}_trace.csv",
                self.program.functions[self.current_func].name
            )
        } else {
            format!(
                "{}_traccia.csv",
                self.program.functions[self.current_func].name
            )
        };
        #[cfg(all(
            not(target_arch = "wasm32"),
            not(target_os = "android"),
            not(target_os = "ios")
        ))]
        {
            if let Some(mut path) = rfd::FileDialog::new()
                .add_filter(t.filter_trace_csv, &["csv"])
                .set_file_name(&default_name)
                .save_file()
            {
                if path.extension().is_none() {
                    path.set_extension("csv");
                }
                match fs::write(&path, csv) {
                    Ok(()) => {
                        let fname = path.file_name().unwrap_or_default().to_string_lossy();
                        self.status = self.lang.fmt_exported_csv(&fname);
                    }
                    Err(e) => self.status = self.lang.fmt_export_csv_error(&e.to_string()),
                }
            }
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let dir = crate::settings::mobile_projects_dir();
            let _ = fs::create_dir_all(&dir);
            let path = dir.join(&default_name);
            match fs::write(&path, csv) {
                Ok(()) => self.status = self.lang.fmt_exported_csv(&default_name),
                Err(e) => self.status = self.lang.fmt_export_csv_error(&e.to_string()),
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            match crate::web_io::download_text_file(&default_name, "text/csv;charset=utf-8", &csv) {
                Ok(()) => self.status = self.lang.fmt_exported_csv(&default_name),
                Err(e) => self.status = self.lang.fmt_export_csv_error(&e),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Program;

    #[test]
    fn html_report_respects_language_and_embeds_svg() {
        let prog = Program::example_sum_loop();
        let pal = Palette::classic();
        let it_html = build_html_report(&prog.functions[0], "Somma <N>", &pal, None, Lang::It);
        assert!(it_html.contains("<html lang=\"it\">"));
        assert!(it_html.contains("Somma &lt;N&gt;"));
        assert!(it_html.contains("Stampa / Salva PDF"));
        assert!(it_html.contains("<svg"));

        let en_html = build_html_report(&prog.functions[0], "Sum", &pal, None, Lang::En);
        assert!(en_html.contains("<html lang=\"en\">"));
        assert!(en_html.contains("Print / Save PDF"));
        assert!(en_html.contains("Download Diagram PNG (2x HD)"));
    }
}
