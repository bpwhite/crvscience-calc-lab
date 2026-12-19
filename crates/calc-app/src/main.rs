// Copyright (C) 2026 CRV Science Network (https://crvscience.com)
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://gnu.org>.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(unsafe_code)]

mod app;
mod math_render;
mod theme;
mod ui_analytics;
mod ui_lab;
mod ui_lesson;
mod ui_menu;
mod ui_notation;
mod ui_practice;
mod ui_roadmap;

use app::{AppTab, CalcLabApp, NavCommand};
use calc_core::{
    benchmark_1d_pde_modes, benchmark_ode_integrator_convergence, benchmark_polynomial_models,
    benchmark_quadrature_convergence, benchmark_root_finding, build_curriculum,
    build_notation_lexicon, check_scalar_equivalence, compute_bayes_binary,
    compute_spearman_rank_correlation, evaluate_1d_pde, fit_ols_linear,
    generate_notation_flash_question, normal_cdf, run_kruskal_wallis, run_mann_whitney_u,
    run_one_way_anova, run_two_sample_inference, score_attempt, solve_planar_system_rk4, Expr,
    LearningRunRecord, Mat2, Mat3, PdeInitialProfile, PdeKind, ProblemGenerator, ProfileStore,
    RunMode, ScienceDomain,
};
use chrono::Utc;

fn run_headless_self_test() -> Result<(), String> {
    println!("Running CalcLab v0.5.0 headless verification suite...");
    let catalog = build_curriculum();
    if catalog.modules.len() != 48 {
        return Err(format!(
            "Expected 48 curriculum modules across 8 stages, found {}",
            catalog.modules.len()
        ));
    }

    // 1. Notation Lexicon & Flash Recognition Verification
    let lexicon = build_notation_lexicon();
    if lexicon.len() < 14 {
        return Err("Notation lexicon entry count below expected minimum.".to_string());
    }
    for s in 0..8_u64 {
        let fq = generate_notation_flash_question(s);
        if fq.correct_index >= 4 || fq.choices[fq.correct_index].is_empty() {
            return Err("Invalid notation flash question choice index.".to_string());
        }
    }

    // 2. Symbolic Differentiation Verification
    let cases = [
        ("x^4 - 3*x^2 + 7", "4*x^3 - 6*x"),
        ("exp(2*x) * cos(3*x)", "2*exp(2*x)*cos(3*x) - 3*exp(2*x)*sin(3*x)"),
        ("ln(1 + x^2)", "(2*x)/(1 + x^2)"),
        ("atan(2*x)", "2/(1 + 4*x^2)"),
    ];
    for (src, expected_deriv) in cases {
        let parsed = Expr::parse(src)?;
        let deriv_str = parsed.differentiate("x").to_plain_string();
        let ok = check_scalar_equivalence(&deriv_str, expected_deriv, &["x"])?;
        if !ok {
            return Err(format!(
                "Derivative mismatch on {}: got {}, expected {}",
                src, deriv_str, expected_deriv
            ));
        }
    }

    // 3. Linear Algebra, ODE/PDE & Probability/Statistics Engines
    let mat = Mat2::new(2.0, 1.0, 1.0, 2.0);
    let diag = mat.diagnostics();
    if (diag.trace - 4.0).abs() > 1e-9 || (diag.det - 3.0).abs() > 1e-9 {
        return Err("Mat2 trace/determinant check failed.".to_string());
    }

    let p = Expr::parse("y")?;
    let q = Expr::parse("-x")?;
    let orbit = solve_planar_system_rk4(&p, &q, 1.0, 0.0, 0.01, 200, 5.0);
    if orbit.len() != 201 {
        return Err("RK4 planar harmonic orbit step count mismatch.".to_string());
    }

    let heat = evaluate_1d_pde(
        PdeKind::HeatDiffusion,
        PdeInitialProfile::TwoModeHarmonic,
        0.2,
        1.0,
        0.5,
        15,
        100,
    );
    if !(heat.l2_energy_ratio > 0.0 && heat.l2_energy_ratio < 1.0) {
        return Err("1D Heat PDE modal dissipation check failed.".to_string());
    }

    if (normal_cdf(0.0, 0.0, 1.0) - 0.5).abs() > 1e-6 {
        return Err("Normal CDF symmetry check failed.".to_string());
    }
    let bayes = compute_bayes_binary(0.05, 0.95, 0.95);
    if !(bayes.posterior_given_pos > 0.49 && bayes.posterior_given_pos < 0.51) {
        return Err("Bayesian binary update check failed.".to_string());
    }
    let ols = fit_ols_linear(&[[0.0, 1.0], [1.0, 3.0], [2.0, 5.0]])
        .ok_or_else(|| "OLS fit returned None".to_string())?;
    if (ols.slope - 2.0).abs() > 1e-9 || (ols.r_squared - 1.0).abs() > 1e-9 {
        return Err("OLS exact collinear test failed.".to_string());
    }

    // 4. Procedural Generator, Named Method Steps & Domain Framing across 48 modules x 6 domains (288 problems)
    let mut verified_problems = 0usize;
    for spec in &catalog.modules {
        for (d_idx, &dom) in ScienceDomain::ALL.iter().enumerate() {
            let prob = ProblemGenerator::generate_with_domain(
                spec.id,
                (d_idx as u64 + 1) * 37,
                dom,
            );
            if prob.steps.is_empty() {
                return Err(format!("No SolutionSteps generated for {}", spec.id));
            }
            let canon = prob.answer.canonical();
            let res = prob.grade(&canon);
            if !res.correct {
                return Err(format!(
                    "Generator self-check failed for {} ({:?}): canonical '{}' -> {}",
                    spec.id, dom, canon, res.feedback
                ));
            }
            verified_problems += 1;
        }
    }

    // 5. Timed Scoring & SQLite Run History Persistence Roundtrip
    let delta = score_attempt(RunMode::QuickBlitz90s, 3, true, 3, 6.0, 0);
    if delta.points_awarded <= 0 || delta.new_streak != 4 {
        return Err("Run scoring multiplier check failed.".to_string());
    }

    let store = ProfileStore::open_in_memory()?;
    store.append_learning_run(&LearningRunRecord {
        id: 0,
        finished_at_utc: Utc::now(),
        mode: RunMode::QuickBlitz90s.short_code().to_string(),
        domain: ScienceDomain::Microbiology.label().to_string(),
        stage_scope: "All 8 Stages".to_string(),
        score: 1850,
        solved_count: 8,
        attempted_count: 9,
        max_streak: 6,
        elapsed_secs: 90.0,
    })?;
    let loaded_runs = store.load_learning_runs(10)?;
    if loaded_runs.len() != 1 || loaded_runs[0].score != 1850 {
        return Err("SQLite learning_runs persistence check failed.".to_string());
    }

    println!(
        "[PASS] Verified Main Menu v0.5.0 build, 48 modules (8 stages), Notation Studio, 6 scientific domains, {} method-step problems, and SQLite run ledger.",
        verified_problems
    );
    Ok(())
}

fn block_on_future<F: std::future::Future>(fut: F) -> F::Output {
    struct ThreadUnparker(std::thread::Thread);
    impl std::task::Wake for ThreadUnparker {
        fn wake(self: std::sync::Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = std::task::Waker::from(std::sync::Arc::new(ThreadUnparker(
        std::thread::current(),
    )));
    let mut cx = std::task::Context::from_waker(&waker);
    let mut fut = std::pin::pin!(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            std::task::Poll::Ready(val) => return val,
            std::task::Poll::Pending => std::thread::park(),
        }
    }
}

fn write_rgba_png(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), String> {
    let row_bytes = (width as usize) * 4;
    if rgba.len() != row_bytes * (height as usize) {
        return Err("RGBA buffer length mismatch".to_string());
    }
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {e}"))?;
        }
    }
    let mut encoded = Vec::with_capacity((width as usize) * (height as usize));
    {
        let mut encoder = png::Encoder::new(&mut encoded, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::High);
        let mut writer = encoder
            .write_header()
            .map_err(|e| format!("Failed to encode PNG header: {e}"))?;
        writer
            .write_image_data(rgba)
            .map_err(|e| format!("Failed to write PNG image data: {e}"))?;
    }
    std::fs::write(path, &encoded).map_err(|e| format!("Failed to write PNG: {e}"))
}

fn calclab_window_icon() -> eframe::egui::IconData {
    const ICO_BYTES: &[u8] = include_bytes!("../assets/calclab.ico");
    // Parse ICO directory and decode the largest embedded PNG entry (256x256).
    if ICO_BYTES.len() >= 6 {
        let count = u16::from_le_bytes([ICO_BYTES[4], ICO_BYTES[5]]) as usize;
        let mut best_slice: Option<&[u8]> = None;
        let mut best_area = 0usize;
        for i in 0..count {
            let off = 6 + i * 16;
            if off + 16 > ICO_BYTES.len() {
                break;
            }
            let w = if ICO_BYTES[off] == 0 { 256 } else { ICO_BYTES[off] as usize };
            let h = if ICO_BYTES[off + 1] == 0 { 256 } else { ICO_BYTES[off + 1] as usize };
            let size = u32::from_le_bytes([
                ICO_BYTES[off + 8],
                ICO_BYTES[off + 9],
                ICO_BYTES[off + 10],
                ICO_BYTES[off + 11],
            ]) as usize;
            let img_off = u32::from_le_bytes([
                ICO_BYTES[off + 12],
                ICO_BYTES[off + 13],
                ICO_BYTES[off + 14],
                ICO_BYTES[off + 15],
            ]) as usize;
            if img_off + size <= ICO_BYTES.len() && ICO_BYTES[img_off..].starts_with(b"\x89PNG\r\n\x1a\n") {
                let area = w * h;
                if area >= best_area {
                    best_area = area;
                    best_slice = Some(&ICO_BYTES[img_off..img_off + size]);
                }
            }
        }
        if let Some(png_slice) = best_slice {
            let decoder = png::Decoder::new(std::io::Cursor::new(png_slice));
            if let Ok(mut reader) = decoder.read_info() {
                let mut buf = vec![0u8; reader.output_buffer_size().unwrap_or(256 * 256 * 4)];
                if let Ok(info) = reader.next_frame(&mut buf) {
                    buf.truncate(info.buffer_size());
                    if info.color_type == png::ColorType::Rgba && info.width > 0 && info.height > 0 {
                        return eframe::egui::IconData {
                            rgba: buf,
                            width: info.width,
                            height: info.height,
                        };
                    }
                }
            }
        }
    }
    // Fallback solid emblem if decoding ever fails
    let mut rgba = vec![0u8; 32 * 32 * 4];
    for px in rgba.chunks_exact_mut(4) {
        px[0] = 20;
        px[1] = 30;
        px[2] = 51;
        px[3] = 255;
    }
    eframe::egui::IconData {
        rgba,
        width: 32,
        height: 32,
    }
}

fn cli_usage_text() -> String {
    format!(
        "CalcLab v{} — Mathematical Mastery & Scientific Calculus Workbench\n\
         Copyright CRV Science Network (https://crvscience.com) | License: GPL-3.0-or-later\n\n\
         USAGE:\n\
           calc-app [OPTIONS]\n\n\
         OPTIONS:\n\
           -h, --help                         Print this help message and exit\n\
           -V, --version                      Print version information and exit\n\
               --self-test                    Run headless curriculum, symbolic, ODE/PDE, and SQLite verification\n\
               --ode-benchmark                Run Euler vs Midpoint/RK2 vs RK4 step-halving convergence benchmark\n\
               --pde-benchmark                Run 1D Spectral Fourier PDE modal convergence benchmark (M=4..40)\n\
               --quadrature-benchmark         Run Riemann / Composite Simpson / Gauss-Legendre (2/4/8-pt) convergence benchmark\n\
               --root-benchmark               Run Bisection / Secant / Newton-Raphson / Brent nonlinear root-finding benchmark\n\
               --matrix-diag <a11,a12,a21,a22> Evaluate 2x2 SVD, kappa_2, rho(A) & phase portrait diagnostics\n\
               --matrix3-diag <9 vals>        Evaluate 3x3 SVD, inverse, rank & Jacobi symmetric eigen-spectrum\n\
               --two-sample <A;B>             Run Welch two-sample t-test, Hedges' g, 95% CI & power (comma lists separated by ';')\n\
               --mann-whitney <A;B>           Run non-parametric Mann-Whitney U test with tie correction & Cliff's delta\n\
               --spearman <X;Y>               Compute tie-adjusted Spearman rank correlation rho & exact Student-t p-value\n\
               --anova <G1;G2;...>            Run exact One-Way ANOVA (Fisher F, exact p-value, eta^2, omega^2) across k >= 2 groups\n\
               --kruskal-wallis <G1;G2;...>   Run non-parametric Kruskal-Wallis H test (tie-adjusted H, Chi^2 p, epsilon^2, eta^2_H)\n\
               --poly-fit <X;Y>               Fit nested OLS polynomials (deg 1..5) and compare AICc, BIC & exact hat-matrix LOOCV RMSE\n\
               --preset <NAME>                Preset for --ode-benchmark (harmonic, damped, lotka, vanderpol), --pde-benchmark (heat, wave, advection), --quadrature-benchmark (sin, gaussian, poly, runge), or --root-benchmark (cos, cubic, exp, kepler)\n\
               --format <table|json|csv>      Output format for benchmarks, matrix diagnostics & statistical tests (default: table)\n\
               --out <PATH>                   Optional file path to write benchmark or matrix output\n\
               --screenshot <PNG>             Render an offscreen 1600x1000 screenshot to <PNG> and exit\n\
               --screenshot-view <1|2|3>, --view <1|2|3>\n\
                                              Select screenshot view for --screenshot (1 = Practice, 2 = ODE Phase Lab, 3 = Notation Studio)",
        env!("CARGO_PKG_VERSION")
    )
}

fn print_cli_help() {
    println!("{}", cli_usage_text());
}

fn run_headless_screenshot(out_path: &std::path::Path, view: u8) -> Result<(), String> {
    use eframe::egui;
    use eframe::egui_wgpu::{self, wgpu};

    const WIDTH: u32 = 1600;
    const HEIGHT: u32 = 1000;
    const BYTES_PER_ROW: u32 = WIDTH * 4;

    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::default());
    let adapter = block_on_future(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        compatible_surface: None,
        force_fallback_adapter: false,
    }))
    .or_else(|| {
        block_on_future(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            compatible_surface: None,
            force_fallback_adapter: true,
        }))
    })
    .ok_or_else(|| "No wgpu adapter available for offscreen screenshot.".to_string())?;

    let (device, queue) =
        block_on_future(adapter.request_device(&wgpu::DeviceDescriptor::default(), None))
            .map_err(|e| format!("wgpu request_device failed: {e}"))?;

    let format = wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);

    let ctx = egui::Context::default();
    let mut app = CalcLabApp::new_with_mode(true);
    app.show_sidebar = true;
    match view {
        2 => {
            app.apply_nav_command(NavCommand::OpenModule {
                module_id: "deq-linear-systems-phase".to_string(),
                tab: AppTab::Lab,
            });
            app.apply_nav_command(NavCommand::OpenLabPreset(
                "deq-linear-systems-phase".to_string(),
            ));
        }
        3 => {
            app.notation_studio.selected_idx = 11; // Boundary Integrals & Curl/Flux Operators
            app.apply_nav_command(NavCommand::OpenTab(AppTab::Notation));
        }
        _ => {
            app.apply_nav_command(NavCommand::OpenModule {
                module_id: "calc-integration-tech".to_string(),
                tab: AppTab::Practice,
            });
            // Select the definite u-substitution integral variant to showcase tall integrals & fractions
            for s in 1..40u64 {
                let p = ProblemGenerator::generate_with_domain(
                    "calc-integration-tech",
                    s,
                    ScienceDomain::General,
                );
                if p.target_equation_latex.contains(r"\int_{0}^{1}") {
                    app.practice.active_problem = p;
                    break;
                }
            }
            app.practice.answer_input = app.practice.active_problem.answer.canonical();
            app.practice.last_outcome =
                Some(app.practice.active_problem.grade(&app.practice.answer_input));
            app.practice.last_points_delta = 120;
            app.practice.hints_revealed = 0;
            app.practice.step_cursor = app.practice.active_problem.steps.len();
        }
    }

    let extent = wgpu::Extent3d {
        width: WIDTH,
        height: HEIGHT,
        depth_or_array_layers: 1,
    };
    let render_tex = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("calclab_headless_target"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let render_view = render_tex.create_view(&wgpu::TextureViewDescriptor::default());

    let staging_buf = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("calclab_headless_readback"),
        size: (BYTES_PER_ROW as u64) * (HEIGHT as u64),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    for frame_idx in 0..4_u32 {
        let raw_input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::Vec2::new(WIDTH as f32, HEIGHT as f32),
            )),
            predicted_dt: 1.0 / 30.0,
            time: Some((frame_idx as f64) * (1.0 / 30.0)),
            ..Default::default()
        };

        let full_output = ctx.run(raw_input, |ctx| {
            app.render_ui(ctx);
        });
        let paint_jobs = ctx.tessellate(full_output.shapes, full_output.pixels_per_point);
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [WIDTH, HEIGHT],
            pixels_per_point: full_output.pixels_per_point,
        };

        for (id, delta) in &full_output.textures_delta.set {
            renderer.update_texture(&device, &queue, *id, delta);
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("calclab_headless_encoder"),
        });
        let user_cmds =
            renderer.update_buffers(&device, &queue, &mut encoder, &paint_jobs, &screen_descriptor);

        {
            let rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("calclab_headless_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &render_view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 15.0 / 255.0,
                            g: 23.0 / 255.0,
                            b: 42.0 / 255.0,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            let mut rpass = rpass.forget_lifetime();
            renderer.render(&mut rpass, &paint_jobs, &screen_descriptor);
        }

        if frame_idx == 3 {
            encoder.copy_texture_to_buffer(
                wgpu::ImageCopyTexture {
                    texture: &render_tex,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::ImageCopyBuffer {
                    buffer: &staging_buf,
                    layout: wgpu::ImageDataLayout {
                        offset: 0,
                        bytes_per_row: Some(BYTES_PER_ROW),
                        rows_per_image: Some(HEIGHT),
                    },
                },
                extent,
            );
        }

        queue.submit(user_cmds.into_iter().chain(std::iter::once(encoder.finish())));
        device.poll(wgpu::Maintain::Wait);

        for id in &full_output.textures_delta.free {
            renderer.free_texture(id);
        }
    }

    let slice = staging_buf.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |res| {
        let _ = tx.send(res);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv()
        .map_err(|e| format!("Readback channel failed: {e}"))?
        .map_err(|e| format!("Staging buffer map failed: {e}"))?;

    let rgba = slice.get_mapped_range().to_vec();
    let _ = slice;
    staging_buf.unmap();

    write_rgba_png(out_path, WIDTH, HEIGHT, &rgba)
}

#[derive(Debug, PartialEq, Eq)]
enum CliAction {
    Help,
    Version,
    SelfTest,
    OdeBenchmark {
        preset: String,
        format: String,
        out: Option<String>,
    },
    PdeBenchmark {
        preset: String,
        format: String,
        out: Option<String>,
    },
    QuadratureBenchmark {
        preset: String,
        format: String,
        out: Option<String>,
    },
    RootBenchmark {
        preset: String,
        format: String,
        out: Option<String>,
    },
    MatrixDiag {
        matrix_csv: String,
        format: String,
        out: Option<String>,
    },
    Matrix3Diag {
        matrix_csv: String,
        format: String,
        out: Option<String>,
    },
    TwoSample {
        samples_spec: String,
        format: String,
        out: Option<String>,
    },
    MannWhitney {
        samples_spec: String,
        format: String,
        out: Option<String>,
    },
    Spearman {
        samples_spec: String,
        format: String,
        out: Option<String>,
    },
    OneWayAnova {
        groups_spec: String,
        format: String,
        out: Option<String>,
    },
    KruskalWallis {
        groups_spec: String,
        format: String,
        out: Option<String>,
    },
    PolyFit {
        samples_spec: String,
        format: String,
        out: Option<String>,
    },
    Screenshot { path: String, view: u8 },
    Gui,
}

fn run_ode_benchmark_cli(
    preset: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (label, p_str, q_str, x0, y0, t_end) = match preset.to_ascii_lowercase().as_str() {
        "damped" => ("Damped Oscillator (x'=y, y'=-2x-0.35y)", "y", "-2.0*x - 0.35*y", 2.2, 0.0, 2.0),
        "lotka" => ("Lotka-Volterra (x'=x(1.2-0.8y), y'=y(-0.9+0.6x))", "x * (1.2 - 0.8*y)", "y * (-0.9 + 0.6*x)", 1.8, 0.8, 2.0),
        "vanderpol" => ("Van der Pol (x'=y, y'=1.1(1-x^2)y-x)", "y", "1.1*(1 - x^2)*y - x", 0.35, 0.25, 2.0),
        "harmonic" => ("Harmonic Oscillator (x'=y, y'=-x)", "y", "-x", 1.0, 0.0, 2.0),
        other => return Err(format!("Unknown ODE preset '{other}'; expected harmonic, damped, lotka, or vanderpol.")),
    };
    let p = Expr::parse(p_str)?;
    let q = Expr::parse(q_str)?;
    let bench = benchmark_ode_integrator_convergence(&p, &q, label, x0, y0, t_end);
    let text = match format.to_ascii_lowercase().as_str() {
        "json" => bench
            .to_json_pretty()
            .map_err(|e| format!("JSON serialize error: {e}"))?,
        "csv" => bench.to_csv(),
        "table" => {
            let mut buf = format!(
                "ODE Integrator Convergence Benchmark — {} (T={:.2})\n\
                 Mean Empirical Orders: Euler={:.4}, Midpoint(RK2)={:.4}, RK4={:.4}\n\
                 {:<16} {:>6} {:>10} {:>6} {:>14} {:>10}\n",
                bench.system_label,
                bench.t_end,
                bench.mean_order_euler,
                bench.mean_order_midpoint_rk2,
                bench.mean_order_rk4,
                "Method",
                "Theory",
                "dt",
                "Steps",
                "AbsError",
                "EmpOrder"
            );
            for r in &bench.rows {
                let ord_s = r
                    .empirical_order
                    .map(|o| format!("{o:.4}"))
                    .unwrap_or_else(|| "-".to_string());
                buf.push_str(&format!(
                    "{:<16} {:>6} {:>10.5} {:>6} {:>14.6e} {:>10}\n",
                    r.method, r.theoretical_order, r.dt, r.steps, r.abs_error, ord_s
                ));
            }
            buf
        }
        other => return Err(format!("Unsupported format '{other}'; expected table, json, or csv.")),
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_pde_benchmark_cli(
    preset: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (kind, profile, alpha, speed, time_t) = match preset.to_ascii_lowercase().as_str() {
        "heat" => (PdeKind::HeatDiffusion, PdeInitialProfile::PluckedTriangle, 0.25, 0.0, 0.4),
        "wave" => (PdeKind::WaveEquation, PdeInitialProfile::PluckedTriangle, 0.0, 1.2, 0.8),
        "advection" => (PdeKind::AdvectionDiffusion, PdeInitialProfile::LocalizedGaussian, 0.04, 1.0, 0.9),
        other => return Err(format!("Unknown PDE preset '{other}'; expected heat, wave, or advection.")),
    };
    let bench = benchmark_1d_pde_modes(kind, profile, alpha, speed, time_t);
    let text = match format.to_ascii_lowercase().as_str() {
        "json" => bench
            .to_json_pretty()
            .map_err(|e| format!("JSON serialize error: {e}"))?,
        "csv" => bench.to_csv(),
        "table" => {
            let mut buf = format!(
                "1D Spectral Fourier PDE Modal Convergence Benchmark — {} ({}, t={:.2})\n\
                 {:>6} {:>16} {:>14} {:>16} {:>12}\n",
                bench.pde_kind,
                bench.profile_label,
                bench.time_t,
                "Modes",
                "L2TruncErr",
                "L2EnergyRatio",
                "BoundaryMaxErr",
                "DecayRate"
            );
            for r in &bench.rows {
                let rate_s = r
                    .empirical_decay_rate
                    .map(|v| format!("{v:.4}"))
                    .unwrap_or_else(|| "-".to_string());
                buf.push_str(&format!(
                    "{:>6} {:>16.6e} {:>14.8} {:>16.6e} {:>12}\n",
                    r.modes, r.l2_truncation_error, r.l2_energy_ratio, r.boundary_max_abs_err, rate_s
                ));
            }
            buf
        }
        other => return Err(format!("Unsupported format '{other}'; expected table, json, or csv.")),
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_matrix_diag_cli(
    matrix_csv: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let parts: Vec<&str> = matrix_csv
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() != 4 {
        return Err(format!(
            "Expected 4 comma-separated entries `a11,a12,a21,a22` for --matrix-diag, got '{}'.",
            matrix_csv
        ));
    }
    let vals: Vec<f64> = parts
        .iter()
        .map(|p| {
            p.parse::<f64>()
                .map_err(|_| format!("Invalid matrix entry '{p}' in --matrix-diag."))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mat = Mat2::new(vals[0], vals[1], vals[2], vals[3]);
    let diag = mat.diagnostics();
    let text = match format.to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&diag)
            .map_err(|e| format!("JSON serialize error: {e}"))?,
        "table" => {
            let kappa = if diag.condition_number_2.is_finite() {
                format!("{:.6}", diag.condition_number_2)
            } else {
                "inf".to_string()
            };
            format!(
                "2x2 Matrix Diagnostics: [[{:.4}, {:.4}], [{:.4}, {:.4}]]\n\
                 tr(A) = {:.6} | det(A) = {:.6} | disc = {:.6} | rank = {}\n\
                 ||A||_F = {:.6} | rho(A) = {:.6} | kappa_2 = {} | sigma = ({:.6}, {:.6})\n\
                 Phase Portrait: {}\n",
                mat.a11,
                mat.a12,
                mat.a21,
                mat.a22,
                diag.trace,
                diag.det,
                diag.discriminant,
                diag.rank,
                diag.frobenius_norm,
                diag.spectral_radius,
                kappa,
                diag.singular_values.0,
                diag.singular_values.1,
                diag.phase_portrait_class
            )
        }
        other => {
            return Err(format!(
                "Unsupported --matrix-diag format '{other}'; expected table or json."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_quadrature_benchmark_cli(
    preset: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (label, expr_src, a, b) = match preset.to_ascii_lowercase().as_str() {
        "sin" => ("sin(x) on [0, pi]", "sin(x)", 0.0, std::f64::consts::PI),
        "gaussian" => ("exp(-x^2) on [0, 2]", "exp(-x^2)", 0.0, 2.0),
        "poly" => ("x^7 - 2*x^3 + 1 on [0, 1]", "x^7 - 2*x^3 + 1", 0.0, 1.0),
        "runge" => ("1 / (1 + 25*x^2) on [-1, 1]", "1 / (1 + 25*x^2)", -1.0, 1.0),
        other => {
            return Err(format!(
                "Unknown quadrature preset '{other}'; expected sin, gaussian, poly, or runge."
            ))
        }
    };
    let expr = Expr::parse(expr_src)?;
    let bench = benchmark_quadrature_convergence(&expr, "x", label, a, b);
    let text = match format.to_ascii_lowercase().as_str() {
        "json" => bench
            .to_json_pretty()
            .map_err(|e| format!("JSON serialize error: {e}"))?,
        "csv" => bench.to_csv(),
        "table" => {
            let mut buf = format!(
                "Numerical Quadrature Convergence Benchmark — {}\n\
                 Ref(Adaptive Simpson) = {:.12} | Orders: Left={:.3}, Mid={:.3}, Trap={:.3}, Simpson={:.3} | GL8(1-panel) err={:.3e}\n\
                 {:<20} {:>6} {:>6} {:>6} {:>16} {:>12} {:>8}\n",
                bench.expression_label,
                bench.reference_value,
                bench.mean_order_left,
                bench.mean_order_midpoint,
                bench.mean_order_trapezoid,
                bench.mean_order_simpson,
                bench.gl8_single_panel_error,
                "Method",
                "Theory",
                "Panels",
                "Evals",
                "Estimate",
                "AbsError",
                "EmpOrd"
            );
            for r in &bench.rows {
                let ord = r
                    .empirical_order
                    .map(|o| format!("{o:.3}"))
                    .unwrap_or_else(|| "-".to_string());
                buf.push_str(&format!(
                    "{:<20} {:>6} {:>6} {:>6} {:>16.10} {:>12.3e} {:>8}\n",
                    r.method, r.theoretical_order, r.panels, r.func_evals, r.estimate, r.abs_error, ord
                ));
            }
            buf
        }
        other => {
            return Err(format!(
                "Unsupported --quadrature-benchmark format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_two_sample_cli(
    samples_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let mut halves = samples_spec.split(';');
    let raw_a = halves
        .next()
        .ok_or_else(|| "Expected '<a1,a2,...;b1,b2,...>' for --two-sample.".to_string())?;
    let raw_b = halves
        .next()
        .ok_or_else(|| "Expected semicolon ';' separating sample A and sample B in --two-sample.".to_string())?;
    if halves.next().is_some() {
        return Err("Expected exactly two semicolon-separated groups in --two-sample.".to_string());
    }
    let parse_vec = |raw: &str, label: &str| -> Result<Vec<f64>, String> {
        let mut vals = Vec::new();
        for tok in raw.split(',').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let v = tok
                .parse::<f64>()
                .map_err(|e| format!("Invalid number '{tok}' in sample {label}: {e}"))?;
            if !v.is_finite() {
                return Err(format!("Non-finite value '{tok}' in sample {label}."));
            }
            vals.push(v);
        }
        if vals.len() < 2 {
            return Err(format!("Sample {label} requires at least 2 finite values."));
        }
        Ok(vals)
    };
    let a = parse_vec(raw_a, "A")?;
    let b = parse_vec(raw_b, "B")?;
    let summary = run_two_sample_inference(&a, &b, 0.05)
        .ok_or_else(|| "Failed to evaluate two-sample Welch inference.".to_string())?;

    let text = match format.to_ascii_lowercase().as_str() {
        "json" => summary
            .to_json_pretty()
            .map_err(|e| format!("JSON serialize error: {e}"))?,
        "csv" => summary.to_csv(),
        "table" => format!(
            "Two-Sample Welch's t-Test & Effect-Size Audit (alpha = {:.2})\n\
             Sample A (n={}): mean = {:.6}, SD = {:.6}\n\
             Sample B (n={}): mean = {:.6}, SD = {:.6}\n\
             Diff (A - B) = {:+.6} (SE = {:.6}), 95% CI = [{:+.6}, {:+.6}]\n\
             Welch t = {:+.6}, df = {:.4}, two-tailed p = {:.6e}\n\
             Cohen's d = {:+.4}, Hedges' g = {:+.4}, approx power = {:.4}\n",
            summary.alpha,
            summary.n_a,
            summary.mean_a,
            summary.sd_a,
            summary.n_b,
            summary.mean_b,
            summary.sd_b,
            summary.diff_mean,
            summary.se_diff_welch,
            summary.ci_low,
            summary.ci_high,
            summary.t_welch,
            summary.df_welch,
            summary.p_value_welch,
            summary.cohens_d,
            summary.hedges_g,
            summary.achieved_power_approx,
        ),
        other => {
            return Err(format!(
                "Unsupported --two-sample format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_root_benchmark_cli(
    preset: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let report = benchmark_root_finding(preset, 1e-12).ok_or_else(|| {
        format!(
            "Unknown --root-benchmark preset '{preset}'; expected cos, cubic, exp, or kepler."
        )
    })?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&report)
            .map_err(|e| format!("Failed to serialize root benchmark JSON: {e}"))?,
        "csv" => report.to_csv(),
        "table" => {
            let mut s = format!(
                "Nonlinear Root-Finding Convergence Benchmark ({}) | Bracket [{:.2}, {:.2}] | Ref r* = {:.12}\n\
                 {:<22} {:>6} {:>7} {:>18} {:>12} {:>12} {:>8}\n",
                report.equation_label,
                report.bracket_a,
                report.bracket_b,
                report.reference_root,
                "Method",
                "Iters",
                "Evals",
                "Root Estimate",
                "|f(r)|",
                "|r - r*|",
                "Order p"
            );
            for r in &report.rows {
                let ord = r
                    .empirical_order_p
                    .map(|p| format!("{p:.3}"))
                    .unwrap_or_else(|| "NA".to_string());
                s.push_str(&format!(
                    "{:<22} {:>6} {:>7} {:>18.12} {:>12.3e} {:>12.3e} {:>8}\n",
                    r.method,
                    r.iterations,
                    r.func_evals,
                    r.root_estimate,
                    r.abs_residual_fx,
                    r.abs_error_vs_ref,
                    ord
                ));
            }
            s
        }
        other => {
            return Err(format!(
                "Unsupported --root-benchmark format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_one_way_anova_cli(
    groups_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let raw_groups: Vec<&str> = groups_spec
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if raw_groups.len() < 2 {
        return Err(
            "Expected at least two semicolon-separated groups '<g1a,g1b,...;g2a,g2b,...>' for --anova."
                .to_string(),
        );
    }
    let mut parsed_groups: Vec<Vec<f64>> = Vec::with_capacity(raw_groups.len());
    for (g_idx, raw) in raw_groups.iter().enumerate() {
        let mut vals = Vec::new();
        for tok in raw.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
            let v = tok.parse::<f64>().map_err(|_| {
                format!("Invalid numeric value '{tok}' in --anova group {}", g_idx + 1)
            })?;
            if !v.is_finite() {
                return Err(format!("Non-finite value '{tok}' in --anova group {}.", g_idx + 1));
            }
            vals.push(v);
        }
        if vals.is_empty() {
            return Err(format!("Group {} in --anova is empty.", g_idx + 1));
        }
        parsed_groups.push(vals);
    }
    let slices: Vec<&[f64]> = parsed_groups.iter().map(|v| v.as_slice()).collect();
    let summary = run_one_way_anova(&slices, 0.05)
        .ok_or_else(|| "Failed to evaluate One-Way ANOVA (require k >= 2 groups and total N > k).".to_string())?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&summary)
            .map_err(|e| format!("Failed to serialize One-Way ANOVA JSON: {e}"))?,
        "csv" => summary.to_csv(),
        "table" => format!(
            "One-Way ANOVA Audit (k = {}, N = {}, alpha = {:.2})\n\
             Grand Mean: {:.6}\n\
             Between Groups: SS = {:.6}, df = {}, MS = {:.6}\n\
             Within Groups:  SS = {:.6}, df = {}, MS = {:.6}\n\
             F({}, {}) = {:.6} | Exact p = {:.6e} | Significant = {}\n\
             Effect Sizes: eta^2 = {:.4} | omega^2 = {:.4}\n",
            summary.group_count,
            summary.total_n,
            summary.alpha,
            summary.grand_mean,
            summary.ss_between,
            summary.df_between,
            summary.ms_between,
            summary.ss_within,
            summary.df_within,
            summary.ms_within,
            summary.df_between,
            summary.df_within,
            summary.f_stat,
            summary.p_value,
            summary.significant_at_alpha,
            summary.eta_squared,
            summary.omega_squared,
        ),
        other => {
            return Err(format!(
                "Unsupported --anova format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_matrix3_diag_cli(
    matrix_csv: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let parts: Vec<&str> = matrix_csv
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if parts.len() != 9 {
        return Err(format!(
            "Expected 9 comma-separated row-major entries for --matrix3-diag, got '{}'.",
            matrix_csv
        ));
    }
    let mut vals = [0.0_f64; 9];
    for (i, p) in parts.iter().enumerate() {
        let v = p
            .parse::<f64>()
            .map_err(|_| format!("Invalid matrix entry '{p}' in --matrix3-diag."))?;
        if !v.is_finite() {
            return Err(format!("Non-finite matrix entry '{p}' in --matrix3-diag."));
        }
        vals[i] = v;
    }
    let mat = Mat3::new([
        [vals[0], vals[1], vals[2]],
        [vals[3], vals[4], vals[5]],
        [vals[6], vals[7], vals[8]],
    ]);
    let diag = mat.diagnostics();
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&diag)
            .map_err(|e| format!("Failed to serialize Mat3 diagnostics JSON: {e}"))?,
        "table" => {
            let eig_line = match diag.symmetric_eigenvalues {
                Some(e) => format!("Symmetric Eigenvalues: [{:.6}, {:.6}, {:.6}]", e[0], e[1], e[2]),
                None => "Symmetric Eigenvalues: N/A (non-symmetric)".to_string(),
            };
            format!(
                "3x3 Matrix Spectral & SVD Diagnostics\n\
                 Trace: {:.6} | Det: {:.6} | Rank: {} | ||A||_F: {:.6}\n\
                 Singular Values: [{:.6}, {:.6}, {:.6}] | kappa_2: {:.6}\n\
                 {}\n\
                 Definiteness: {} | Invertible: {}\n",
                diag.trace,
                diag.det,
                diag.rank,
                diag.frobenius_norm,
                diag.singular_values[0],
                diag.singular_values[1],
                diag.singular_values[2],
                diag.condition_number_2,
                eig_line,
                diag.definiteness,
                diag.inverse.is_some(),
            )
        }
        other => {
            return Err(format!(
                "Unsupported --matrix3-diag format '{other}'; expected table or json."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn parse_two_numeric_lists(spec: &str, flag: &str) -> Result<(Vec<f64>, Vec<f64>), String> {
    let parts: Vec<&str> = spec.split(';').map(|s| s.trim()).collect();
    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(format!(
            "Expected two semicolon-separated comma lists '<a1,a2,...;b1,b2,...>' for {flag}."
        ));
    }
    let parse_list = |raw: &str, label: &str| -> Result<Vec<f64>, String> {
        let mut out = Vec::new();
        for tok in raw.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
            let v = tok
                .parse::<f64>()
                .map_err(|_| format!("Invalid numeric value '{tok}' in {flag} {label}."))?;
            if !v.is_finite() {
                return Err(format!("Non-finite value '{tok}' in {flag} {label}."));
            }
            out.push(v);
        }
        Ok(out)
    };
    Ok((parse_list(parts[0], "first list")?, parse_list(parts[1], "second list")?))
}

fn run_mann_whitney_cli(
    samples_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (a, b) = parse_two_numeric_lists(samples_spec, "--mann-whitney")?;
    let summary = run_mann_whitney_u(&a, &b, 0.05)
        .ok_or_else(|| "Failed to evaluate Mann-Whitney U (require >= 2 finite values per group).".to_string())?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&summary)
            .map_err(|e| format!("Failed to serialize Mann-Whitney JSON: {e}"))?,
        "csv" => summary.to_csv(),
        "table" => format!(
            "Mann-Whitney U Non-Parametric Test (n_A = {}, n_B = {}, alpha = {:.2})\n\
             Rank Sums: R_A = {:.2}, R_B = {:.2} | U_A = {:.2}, U_B = {:.2}, U_min = {:.2}\n\
             Tie Groups: {} | z = {:.4} | Two-tailed p = {:.6e} | Significant = {}\n\
             Effect Size: Rank-biserial r = {:.4} | Cliff's delta = {:.4}\n",
            summary.n_a,
            summary.n_b,
            summary.alpha,
            summary.rank_sum_a,
            summary.rank_sum_b,
            summary.u_a,
            summary.u_b,
            summary.u_min,
            summary.tie_groups,
            summary.z_stat,
            summary.p_value_two_tailed,
            summary.significant_at_alpha,
            summary.rank_biserial_r,
            summary.cliff_delta,
        ),
        other => {
            return Err(format!(
                "Unsupported --mann-whitney format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_spearman_cli(
    samples_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (x, y) = parse_two_numeric_lists(samples_spec, "--spearman")?;
    let summary = compute_spearman_rank_correlation(&x, &y)
        .ok_or_else(|| "Failed to evaluate Spearman rank correlation (require equal-length non-constant lists with n >= 3).".to_string())?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => serde_json::to_string_pretty(&summary)
            .map_err(|e| format!("Failed to serialize Spearman JSON: {e}"))?,
        "csv" => summary.to_csv(),
        "table" => format!(
            "Spearman Rank Correlation Audit (n = {}, df = {})\n\
             rho = {:.6} | t = {:.4} | Two-tailed p = {:.6e}\n\
             Tie Groups: X = {}, Y = {}\n",
            summary.n,
            summary.df,
            summary.rho,
            summary.t_stat,
            summary.p_value_two_tailed,
            summary.tie_groups_x,
            summary.tie_groups_y,
        ),
        other => {
            return Err(format!(
                "Unsupported --spearman format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_kruskal_wallis_cli(
    groups_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let raw_groups: Vec<&str> = groups_spec
        .split(';')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if raw_groups.len() < 2 {
        return Err(
            "Expected at least two semicolon-separated groups '<g1a,g1b,...;g2a,g2b,...>' for --kruskal-wallis."
                .to_string(),
        );
    }
    let mut parsed_groups: Vec<Vec<f64>> = Vec::with_capacity(raw_groups.len());
    for (g_idx, raw) in raw_groups.iter().enumerate() {
        let mut vals = Vec::new();
        for tok in raw.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
            let v = tok.parse::<f64>().map_err(|_| {
                format!(
                    "Invalid numeric value '{tok}' in --kruskal-wallis group {}",
                    g_idx + 1
                )
            })?;
            if !v.is_finite() {
                return Err(format!(
                    "Non-finite value '{tok}' in --kruskal-wallis group {}.",
                    g_idx + 1
                ));
            }
            vals.push(v);
        }
        if vals.is_empty() {
            return Err(format!("Group {} in --kruskal-wallis is empty.", g_idx + 1));
        }
        parsed_groups.push(vals);
    }
    let slices: Vec<&[f64]> = parsed_groups.iter().map(|v| v.as_slice()).collect();
    let summary = run_kruskal_wallis(&slices, 0.05).ok_or_else(|| {
        "Failed to evaluate Kruskal-Wallis H (require k >= 2 groups and total N > k).".to_string()
    })?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => summary
            .to_json_pretty()
            .map_err(|e| format!("Failed to serialize Kruskal-Wallis JSON: {e}"))?,
        "csv" => summary.to_csv(),
        "table" => format!(
            "Kruskal-Wallis Non-Parametric H Test (k = {}, N = {}, df = {}, alpha = {:.2})\n\
             H (uncorrected) = {:.6} | Tie Correction C = {:.6} | H (adjusted) = {:.6}\n\
             Asymptotic Chi^2 p = {:.6e} | Significant = {} | Tie Groups = {}\n\
             Effect Sizes: epsilon^2 = {:.4} | eta^2_H = {:.4}\n",
            summary.group_count,
            summary.total_n,
            summary.df,
            summary.alpha,
            summary.h_uncorrected,
            summary.tie_correction_factor,
            summary.h_adjusted,
            summary.p_value,
            summary.significant_at_alpha,
            summary.tie_groups,
            summary.epsilon_squared,
            summary.eta_squared_h,
        ),
        other => {
            return Err(format!(
                "Unsupported --kruskal-wallis format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn run_poly_fit_cli(
    samples_spec: &str,
    format: &str,
    out: Option<&str>,
) -> Result<String, String> {
    let (x, y) = parse_two_numeric_lists(samples_spec, "--poly-fit")?;
    if x.len() != y.len() || x.len() < 3 {
        return Err(
            "Expected equal-length X and Y lists with at least 3 finite points for --poly-fit."
                .to_string(),
        );
    }
    let pts: Vec<[f64; 2]> = x.into_iter().zip(y).map(|(xi, yi)| [xi, yi]).collect();
    let report = benchmark_polynomial_models(&pts, 5).ok_or_else(|| {
        "Failed to fit polynomial models (check X variance and sample size n >= 3).".to_string()
    })?;
    let text = match format.trim().to_ascii_lowercase().as_str() {
        "json" => report
            .to_json_pretty()
            .map_err(|e| format!("Failed to serialize polynomial model JSON: {e}"))?,
        "csv" => report.to_csv(),
        "table" => {
            let best_loo = report
                .best_degree_loocv
                .map(|d| format!("deg {d}"))
                .unwrap_or_else(|| "NA".to_string());
            let mut buf = format!(
                "Polynomial Least-Squares Model Selection (n = {}, max degree = {})\n\
                 Best Degree -> AICc: deg {} | BIC: deg {} | Exact LOOCV: {}\n\
                 {:>3} {:>12} {:>10} {:>10} {:>10} {:>10} {:>12}\n",
                report.n,
                report.max_degree_tested,
                report.best_degree_aicc,
                report.best_degree_bic,
                best_loo,
                "Deg",
                "RMSE",
                "R^2",
                "AdjR^2",
                "AICc",
                "BIC",
                "LOOCV_RMSE"
            );
            for m in &report.models {
                let aicc_s = m
                    .aicc
                    .map(|v| format!("{v:.3}"))
                    .unwrap_or_else(|| "NA".to_string());
                let loo_s = m
                    .loocv_rmse
                    .map(|v| format!("{v:.6}"))
                    .unwrap_or_else(|| "NA".to_string());
                buf.push_str(&format!(
                    "{:>3} {:>12.6} {:>10.6} {:>10.6} {:>10} {:>10.3} {:>12}\n",
                    m.degree, m.rmse, m.r_squared, m.adj_r_squared, aicc_s, m.bic, loo_s
                ));
            }
            buf
        }
        other => {
            return Err(format!(
                "Unsupported --poly-fit format '{other}'; expected table, json, or csv."
            ))
        }
    };
    if let Some(path) = out {
        std::fs::write(path, &text).map_err(|e| format!("Failed writing {path}: {e}"))?;
    }
    Ok(text)
}

fn parse_cli_args(args: &[String]) -> Result<CliAction, String> {
    if args.len() <= 1 {
        return Ok(CliAction::Gui);
    }

    let mut help = false;
    let mut version = false;
    let mut self_test = false;
    let mut ode_benchmark = false;
    let mut pde_benchmark = false;
    let mut quadrature_benchmark = false;
    let mut root_benchmark = false;
    let mut matrix_diag: Option<String> = None;
    let mut matrix3_diag: Option<String> = None;
    let mut two_sample: Option<String> = None;
    let mut mann_whitney: Option<String> = None;
    let mut spearman: Option<String> = None;
    let mut anova: Option<String> = None;
    let mut kruskal_wallis: Option<String> = None;
    let mut poly_fit: Option<String> = None;
    let mut preset: Option<String> = None;
    let mut format: Option<String> = None;
    let mut out: Option<String> = None;
    let mut screenshot_path: Option<String> = None;
    let mut view: Option<u8> = None;

    let mut idx = 1usize;
    while idx < args.len() {
        let arg = args[idx].as_str();
        match arg {
            "--help" | "-h" => {
                if help {
                    return Err(format!("Duplicate option '{arg}'."));
                }
                help = true;
                idx += 1;
            }
            "--version" | "-V" => {
                if version {
                    return Err(format!("Duplicate option '{arg}'."));
                }
                version = true;
                idx += 1;
            }
            "--self-test" => {
                if self_test {
                    return Err("Duplicate option '--self-test'.".to_string());
                }
                self_test = true;
                idx += 1;
            }
            "--ode-benchmark" => {
                if ode_benchmark {
                    return Err("Duplicate option '--ode-benchmark'.".to_string());
                }
                ode_benchmark = true;
                idx += 1;
            }
            "--pde-benchmark" => {
                if pde_benchmark {
                    return Err("Duplicate option '--pde-benchmark'.".to_string());
                }
                pde_benchmark = true;
                idx += 1;
            }
            "--quadrature-benchmark" => {
                if quadrature_benchmark {
                    return Err("Duplicate option '--quadrature-benchmark'.".to_string());
                }
                quadrature_benchmark = true;
                idx += 1;
            }
            "--root-benchmark" => {
                if root_benchmark {
                    return Err("Duplicate option '--root-benchmark'.".to_string());
                }
                root_benchmark = true;
                idx += 1;
            }
            "--matrix-diag" => {
                if matrix_diag.is_some() {
                    return Err("Duplicate option '--matrix-diag'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing 4 comma-separated values after '--matrix-diag'.".to_string());
                };
                matrix_diag = Some(raw.to_string());
                idx += 2;
            }
            "--matrix3-diag" => {
                if matrix3_diag.is_some() {
                    return Err("Duplicate option '--matrix3-diag'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing 9 comma-separated values after '--matrix3-diag'.".to_string());
                };
                matrix3_diag = Some(raw.to_string());
                idx += 2;
            }
            "--two-sample" => {
                if two_sample.is_some() {
                    return Err("Duplicate option '--two-sample'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing '<a1,a2,...;b1,b2,...>' after '--two-sample'.".to_string());
                };
                two_sample = Some(raw.to_string());
                idx += 2;
            }
            "--mann-whitney" => {
                if mann_whitney.is_some() {
                    return Err("Duplicate option '--mann-whitney'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing '<a1,a2,...;b1,b2,...>' after '--mann-whitney'.".to_string());
                };
                mann_whitney = Some(raw.to_string());
                idx += 2;
            }
            "--spearman" => {
                if spearman.is_some() {
                    return Err("Duplicate option '--spearman'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing '<x1,x2,...;y1,y2,...>' after '--spearman'.".to_string());
                };
                spearman = Some(raw.to_string());
                idx += 2;
            }
            "--anova" => {
                if anova.is_some() {
                    return Err("Duplicate option '--anova'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing '<g1a,g1b,...;g2a,g2b,...>' after '--anova'.".to_string());
                };
                anova = Some(raw.to_string());
                idx += 2;
            }
            "--kruskal-wallis" => {
                if kruskal_wallis.is_some() {
                    return Err("Duplicate option '--kruskal-wallis'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err(
                        "Missing '<g1a,g1b,...;g2a,g2b,...>' after '--kruskal-wallis'.".to_string(),
                    );
                };
                kruskal_wallis = Some(raw.to_string());
                idx += 2;
            }
            "--poly-fit" => {
                if poly_fit.is_some() {
                    return Err("Duplicate option '--poly-fit'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing '<x1,x2,...;y1,y2,...>' after '--poly-fit'.".to_string());
                };
                poly_fit = Some(raw.to_string());
                idx += 2;
            }
            "--preset" => {
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing preset name after '--preset'.".to_string());
                };
                preset = Some(raw.to_string());
                idx += 2;
            }
            "--format" => {
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing format after '--format' (expected table, json, or csv).".to_string());
                };
                format = Some(raw.to_string());
                idx += 2;
            }
            "--out" => {
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing output path after '--out'.".to_string());
                };
                out = Some(raw.to_string());
                idx += 2;
            }
            "--screenshot" => {
                if screenshot_path.is_some() {
                    return Err("Duplicate option '--screenshot'.".to_string());
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err("Missing output PNG path after '--screenshot'.".to_string());
                };
                if raw.starts_with('-') {
                    return Err(format!(
                        "Invalid output PNG path '{raw}' after '--screenshot' (expected a filename, not an option)."
                    ));
                }
                screenshot_path = Some(raw.to_string());
                idx += 2;
            }
            "--screenshot-view" | "--view" => {
                if view.is_some() {
                    return Err(format!("Duplicate screenshot view option '{arg}'."));
                }
                let Some(raw) = args.get(idx + 1).map(|s| s.trim()).filter(|s| !s.is_empty()) else {
                    return Err(format!(
                        "Missing view index after '{arg}' (expected 1, 2, or 3)."
                    ));
                };
                if raw.starts_with('-') {
                    return Err(format!(
                        "Invalid view index '{raw}' after '{arg}' (expected 1, 2, or 3)."
                    ));
                }
                let parsed = raw.parse::<u8>().ok().filter(|v| (1..=3).contains(v));
                let Some(v) = parsed else {
                    return Err(format!(
                        "Unsupported screenshot view '{raw}' after '{arg}' (expected 1, 2, or 3)."
                    ));
                };
                view = Some(v);
                idx += 2;
            }
            _ if arg.starts_with('-') => {
                return Err(format!("Unknown option '{arg}'."));
            }
            _ => {
                return Err(format!("Unexpected positional argument '{arg}'."));
            }
        }
    }

    if help {
        if version
            || self_test
            || ode_benchmark
            || pde_benchmark
            || quadrature_benchmark
            || matrix_diag.is_some()
            || two_sample.is_some()
            || screenshot_path.is_some()
            || view.is_some()
        {
            return Err("Option '--help' cannot be combined with other options.".to_string());
        }
        return Ok(CliAction::Help);
    }

    if version {
        if self_test
            || ode_benchmark
            || pde_benchmark
            || quadrature_benchmark
            || matrix_diag.is_some()
            || two_sample.is_some()
            || screenshot_path.is_some()
            || view.is_some()
        {
            return Err("Option '--version' cannot be combined with other options.".to_string());
        }
        return Ok(CliAction::Version);
    }

    if self_test {
        if ode_benchmark
            || pde_benchmark
            || quadrature_benchmark
            || matrix_diag.is_some()
            || two_sample.is_some()
            || screenshot_path.is_some()
            || view.is_some()
        {
            return Err(
                "Option '--self-test' cannot be combined with screenshot or benchmark options.".to_string(),
            );
        }
        return Ok(CliAction::SelfTest);
    }

    if ode_benchmark {
        if pde_benchmark
            || quadrature_benchmark
            || matrix_diag.is_some()
            || two_sample.is_some()
            || screenshot_path.is_some()
            || view.is_some()
        {
            return Err(
                "Option '--ode-benchmark' cannot be combined with screenshot or other benchmark options.".to_string(),
            );
        }
        return Ok(CliAction::OdeBenchmark {
            preset: preset.unwrap_or_else(|| "harmonic".to_string()),
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if pde_benchmark {
        if quadrature_benchmark
            || matrix_diag.is_some()
            || two_sample.is_some()
            || screenshot_path.is_some()
            || view.is_some()
        {
            return Err(
                "Option '--pde-benchmark' cannot be combined with screenshot or other benchmark options.".to_string(),
            );
        }
        return Ok(CliAction::PdeBenchmark {
            preset: preset.unwrap_or_else(|| "wave".to_string()),
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if quadrature_benchmark {
        if matrix_diag.is_some() || two_sample.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--quadrature-benchmark' cannot be combined with screenshot or matrix-diag options.".to_string(),
            );
        }
        return Ok(CliAction::QuadratureBenchmark {
            preset: preset.unwrap_or_else(|| "gaussian".to_string()),
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(matrix_csv) = matrix_diag {
        if two_sample.is_some() || preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--matrix-diag' cannot be combined with preset, two-sample, or screenshot options.".to_string(),
            );
        }
        return Ok(CliAction::MatrixDiag {
            matrix_csv,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(samples_spec) = two_sample {
        if root_benchmark || anova.is_some() || preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--two-sample' cannot be combined with preset, benchmark, anova, or screenshot options.".to_string(),
            );
        }
        return Ok(CliAction::TwoSample {
            samples_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if root_benchmark {
        if anova.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--root-benchmark' cannot be combined with anova or screenshot options.".to_string(),
            );
        }
        return Ok(CliAction::RootBenchmark {
            preset: preset.unwrap_or_else(|| "cos".to_string()),
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(groups_spec) = anova {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--anova' cannot be combined with preset or screenshot options.".to_string(),
            );
        }
        return Ok(CliAction::OneWayAnova {
            groups_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(matrix_csv) = matrix3_diag {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--matrix3-diag' cannot be combined with preset or screenshot options."
                    .to_string(),
            );
        }
        return Ok(CliAction::Matrix3Diag {
            matrix_csv,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(samples_spec) = mann_whitney {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--mann-whitney' cannot be combined with preset or screenshot options."
                    .to_string(),
            );
        }
        return Ok(CliAction::MannWhitney {
            samples_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(samples_spec) = spearman {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--spearman' cannot be combined with preset or screenshot options."
                    .to_string(),
            );
        }
        return Ok(CliAction::Spearman {
            samples_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(groups_spec) = kruskal_wallis {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--kruskal-wallis' cannot be combined with preset or screenshot options."
                    .to_string(),
            );
        }
        return Ok(CliAction::KruskalWallis {
            groups_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if let Some(samples_spec) = poly_fit {
        if preset.is_some() || screenshot_path.is_some() || view.is_some() {
            return Err(
                "Option '--poly-fit' cannot be combined with preset or screenshot options."
                    .to_string(),
            );
        }
        return Ok(CliAction::PolyFit {
            samples_spec,
            format: format.unwrap_or_else(|| "table".to_string()),
            out,
        });
    }

    if preset.is_some() || format.is_some() || out.is_some() {
        return Err("Options '--preset', '--format', and '--out' require a benchmark, matrix diagnostic, or statistical test flag.".to_string());
    }

    match (screenshot_path, view) {
        (Some(path), v) => Ok(CliAction::Screenshot {
            path,
            view: v.unwrap_or(1),
        }),
        (None, Some(_)) => {
            Err("Option '--screenshot-view' / '--view' requires '--screenshot <PNG>'.".to_string())
        }
        (None, None) => Ok(CliAction::Gui),
    }
}

fn main() -> eframe::Result<()> {
    #[cfg(windows)]
    if std::env::args_os().len() > 1 {
        #[allow(unsafe_code)]
        unsafe {
            windows_sys::Win32::System::Console::AttachConsole(
                windows_sys::Win32::System::Console::ATTACH_PARENT_PROCESS,
            );
        }
    }

    let args: Vec<String> = std::env::args().collect();
    let action = match parse_cli_args(&args) {
        Ok(action) => action,
        Err(msg) => {
            eprintln!("[CalcLab CLI Error] {}\n\n{}", msg, cli_usage_text());
            std::process::exit(2);
        }
    };

    match action {
        CliAction::Help => {
            print_cli_help();
            return Ok(());
        }
        CliAction::Version => {
            println!("calc-app {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        CliAction::SelfTest => {
            if let Err(err) = run_headless_self_test() {
                eprintln!("[FAIL] {}", err);
                std::process::exit(1);
            }
            return Ok(());
        }
        CliAction::OdeBenchmark {
            preset,
            format,
            out,
        } => {
            match run_ode_benchmark_cli(&preset, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote ODE convergence benchmark ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab ODE Benchmark Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::PdeBenchmark {
            preset,
            format,
            out,
        } => {
            match run_pde_benchmark_cli(&preset, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote PDE modal convergence benchmark ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab PDE Benchmark Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::QuadratureBenchmark {
            preset,
            format,
            out,
        } => {
            match run_quadrature_benchmark_cli(&preset, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote quadrature convergence benchmark ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Quadrature Benchmark Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::MatrixDiag {
            matrix_csv,
            format,
            out,
        } => {
            match run_matrix_diag_cli(&matrix_csv, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote 2x2 matrix diagnostics ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Matrix Diagnostics Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::TwoSample {
            samples_spec,
            format,
            out,
        } => {
            match run_two_sample_cli(&samples_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote two-sample Welch inference ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Two-Sample Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::RootBenchmark {
            preset,
            format,
            out,
        } => {
            match run_root_benchmark_cli(&preset, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote root-finding convergence benchmark ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Root Benchmark Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::OneWayAnova {
            groups_spec,
            format,
            out,
        } => {
            match run_one_way_anova_cli(&groups_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote One-Way ANOVA audit ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab ANOVA Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::Matrix3Diag {
            matrix_csv,
            format,
            out,
        } => {
            match run_matrix3_diag_cli(&matrix_csv, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote 3x3 matrix diagnostics ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Mat3 Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::MannWhitney {
            samples_spec,
            format,
            out,
        } => {
            match run_mann_whitney_cli(&samples_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote Mann-Whitney U test ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Mann-Whitney Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::Spearman {
            samples_spec,
            format,
            out,
        } => {
            match run_spearman_cli(&samples_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote Spearman rank correlation ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Spearman Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::KruskalWallis {
            groups_spec,
            format,
            out,
        } => {
            match run_kruskal_wallis_cli(&groups_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote Kruskal-Wallis H audit ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab Kruskal-Wallis Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::PolyFit {
            samples_spec,
            format,
            out,
        } => {
            match run_poly_fit_cli(&samples_spec, &format, out.as_deref()) {
                Ok(text) => {
                    if let Some(p) = out {
                        println!("Wrote polynomial model selection ({format}) to {p}");
                    } else {
                        println!("{text}");
                    }
                }
                Err(err) => {
                    eprintln!("[CalcLab PolyFit Error] {err}");
                    std::process::exit(1);
                }
            }
            return Ok(());
        }
        CliAction::Screenshot { path, view } => {
            let out_path = std::path::PathBuf::from(&path);
            if let Err(err) = run_headless_screenshot(&out_path, view) {
                eprintln!("[CalcLab Screenshot Error] {}", err);
                std::process::exit(1);
            }
            println!(
                "Saved {} (1600x1000 RGBA offscreen screenshot, view {view})",
                out_path.display()
            );
            return Ok(());
        }
        CliAction::Gui => {}
    }

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("CalcLab v0.5 — Main Menu | Notation -> Algebra -> Trig -> Calc -> LinAlg -> AdvCalc -> ODE/PDE -> Prob & Stats")
            .with_inner_size([1460.0, 910.0])
            .with_min_inner_size([1060.0, 680.0])
            .with_icon(std::sync::Arc::new(calclab_window_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "CalcLab",
        native_options,
        Box::new(|cc| Ok(Box::new(CalcLabApp::new(cc)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn write_rgba_png_roundtrip_and_compression() {
        let w = 160u32;
        let h = 100u32;
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h {
            for x in 0..w {
                rgba.push(((x * 255) / w) as u8);
                rgba.push(((y * 255) / h) as u8);
                rgba.push(64);
                rgba.push(255);
            }
        }
        let tmp = std::env::temp_dir().join("calclab_png_roundtrip_test.png");
        write_rgba_png(&tmp, w, h, &rgba).expect("write compressed PNG");
        let bytes = std::fs::read(&tmp).expect("read PNG back");
        assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n"));
        assert!(
            bytes.len() < rgba.len() / 2,
            "Expected DEFLATE compression well under raw size, got {} vs {}",
            bytes.len(),
            rgba.len()
        );
        let decoder = png::Decoder::new(std::io::Cursor::new(&bytes));
        let mut reader = decoder.read_info().expect("decode PNG header");
        let mut out = vec![0u8; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut out).expect("decode PNG frame");
        assert_eq!(info.width, w);
        assert_eq!(info.height, h);
        assert_eq!(&out[..info.buffer_size()], rgba.as_slice());
        let _ = std::fs::remove_file(&tmp);
    }

    #[test]
    fn calclab_window_icon_has_valid_rgba_dimensions() {
        let icon = calclab_window_icon();
        assert!(icon.width >= 32 && icon.height >= 32);
        assert_eq!(
            icon.rgba.len(),
            (icon.width as usize) * (icon.height as usize) * 4
        );
        assert!(icon.rgba.chunks_exact(4).any(|px| px[3] > 0));
    }

    #[test]
    fn parse_cli_args_handles_valid_modes_and_views() {
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_string()).collect::<Vec<_>>();
        assert_eq!(parse_cli_args(&s(&[])), Ok(CliAction::Gui));
        assert_eq!(parse_cli_args(&s(&["calc-app"])), Ok(CliAction::Gui));
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "--help"])),
            Ok(CliAction::Help)
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "-h"])),
            Ok(CliAction::Help)
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "--version"])),
            Ok(CliAction::Version)
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "-V"])),
            Ok(CliAction::Version)
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "--self-test"])),
            Ok(CliAction::SelfTest)
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "--screenshot", "out.png"])),
            Ok(CliAction::Screenshot {
                path: "out.png".to_string(),
                view: 1,
            })
        );
        assert_eq!(
            parse_cli_args(&s(&[
                "calc-app",
                "--screenshot",
                "out.png",
                "--screenshot-view",
                "2"
            ])),
            Ok(CliAction::Screenshot {
                path: "out.png".to_string(),
                view: 2,
            })
        );
        assert_eq!(
            parse_cli_args(&s(&["calc-app", "--view", "3", "--screenshot", "out.png"])),
            Ok(CliAction::Screenshot {
                path: "out.png".to_string(),
                view: 3,
            })
        );
    }

    #[test]
    fn parse_cli_args_rejects_invalid_flags_values_and_combinations() {
        let s = |v: &[&str]| v.iter().map(|x| (*x).to_string()).collect::<Vec<_>>();
        let invalid_cases: Vec<&[&str]> = vec![
            &["calc-app", "--bogus-flag"],
            &["calc-app", "--screenshot-view", "2"],
            &["calc-app", "--view", "2"],
            &["calc-app", "bogus_positional"],
            &["calc-app", "--screenshot"],
            &["calc-app", "--screenshot", ""],
            &["calc-app", "--screenshot", "   "],
            &["calc-app", "--screenshot", "--self-test"],
            &["calc-app", "--screenshot", "--help"],
            &["calc-app", "--screenshot", "-h"],
            &["calc-app", "--screenshot", "-badname.png"],
            &["calc-app", "--help", "--bogus-flag"],
            &["calc-app", "-h", "--bogus-flag"],
            &["calc-app", "--help", "bogus_positional"],
            &["calc-app", "--help", "--self-test"],
            &["calc-app", "--self-test", "--bogus-flag"],
            &["calc-app", "--self-test", "--screenshot", "out.png"],
            &["calc-app", "--self-test", "--view", "2"],
            &["calc-app", "--screenshot", "out.png", "--view", "abc"],
            &["calc-app", "--screenshot", "out.png", "--view", "9"],
            &["calc-app", "--screenshot", "out.png", "--view", "0"],
            &["calc-app", "--screenshot", "out.png", "--view", "4"],
            &["calc-app", "--screenshot", "out.png", "--screenshot-view"],
            &["calc-app", "--screenshot", "out.png", "--view", "--self-test"],
            &["calc-app", "--screenshot", "out.png", "-z"],
            &["calc-app", "--screenshot", "out.png", "extra_positional"],
            &["calc-app", "--screenshot", "a.png", "--screenshot", "b.png"],
            &["calc-app", "--screenshot", "a.png", "--view", "1", "--view", "2"],
            &["calc-app", "--version", "--help"],
            &["calc-app", "-V", "--self-test"],
            &["calc-app", "--version", "-V"],
        ];
        for case in invalid_cases {
            assert!(
                parse_cli_args(&s(case)).is_err(),
                "Expected error for CLI args {:?}",
                case
            );
        }
    }

    #[test]
    fn cli_usage_text_documents_view_and_screenshot_view() {
        let usage = cli_usage_text();
        assert!(usage.contains("-V, --version"));
        assert!(usage.contains("--screenshot-view <1|2|3>"));
        assert!(usage.contains("--view <1|2|3>"));
        assert!(usage.contains("--ode-benchmark"));
        assert!(usage.contains("--pde-benchmark"));
    }

    #[test]
    fn cli_ode_benchmark_runs_json_and_csv() {
        let json = run_ode_benchmark_cli("harmonic", "json", None).expect("json benchmark");
        assert!(json.contains("\"mean_order_rk4\""));
        let csv = run_ode_benchmark_cli("damped", "csv", None).expect("csv benchmark");
        assert_eq!(csv.lines().count(), 13);
        assert!(run_ode_benchmark_cli("unknown", "table", None).is_err());
    }

    #[test]
    fn cli_pde_benchmark_runs_json_and_csv() {
        let json = run_pde_benchmark_cli("wave", "json", None).expect("json pde benchmark");
        assert!(json.contains("\"calclab_pde_modal_benchmark_v1\""));
        let csv = run_pde_benchmark_cli("heat", "csv", None).expect("csv pde benchmark");
        assert_eq!(csv.lines().count(), 8);
        assert!(run_pde_benchmark_cli("unknown", "table", None).is_err());
    }

    #[test]
    fn cli_matrix_diag_computes_condition_number_and_spectral_radius() {
        let json = run_matrix_diag_cli("2,1,1,2", "json", None).expect("json matrix diag");
        assert!(json.contains("\"condition_number_2\": 3.0"));
        assert!(json.contains("\"spectral_radius\": 3.0"));
        let tbl = run_matrix_diag_cli("0.8,0.4,0.4,0.2", "table", None).expect("table matrix diag");
        assert!(tbl.contains("kappa_2 = inf"));
        assert!(run_matrix_diag_cli("1,2,3", "table", None).is_err());
    }

    #[test]
    fn cli_quadrature_benchmark_runs_json_csv_and_table() {
        let json =
            run_quadrature_benchmark_cli("gaussian", "json", None).expect("json quadrature");
        assert!(json.contains("\"calclab_quadrature_benchmark_v1\""));
        let csv = run_quadrature_benchmark_cli("sin", "csv", None).expect("csv quadrature");
        assert!(csv.contains("Gauss-Legendre 8-pt"));
        let tbl = run_quadrature_benchmark_cli("poly", "table", None).expect("table quadrature");
        assert!(tbl.contains("Numerical Quadrature Convergence Benchmark"));
        assert!(run_quadrature_benchmark_cli("unknown", "table", None).is_err());
    }

    #[test]
    fn cli_two_sample_welch_runs_table_json_and_csv() {
        let json = run_two_sample_cli("12.1,13.4,12.8,14.0;10.2,9.8,10.5,11.1", "json", None)
            .expect("json two-sample");
        assert!(json.contains("\"calclab_two_sample_welch_v1\""));
        let csv = run_two_sample_cli("12.1,13.4,12.8;10.2,9.8,10.5", "csv", None)
            .expect("csv two-sample");
        assert!(csv.contains("t_welch,df_welch,p_value_welch"));
        let tbl = run_two_sample_cli("5.0,6.0,7.0;1.0,2.0,3.0", "table", None)
            .expect("table two-sample");
        assert!(tbl.contains("Two-Sample Welch's t-Test"));
        assert!(run_two_sample_cli("1.0,2.0", "table", None).is_err());
    }

    #[test]
    fn cli_root_benchmark_and_anova_run_table_json_and_csv() {
        let r_json = run_root_benchmark_cli("kepler", "json", None).expect("json root");
        assert!(r_json.contains("\"calclab_root_benchmark_v1\""));
        let r_csv = run_root_benchmark_cli("cos", "csv", None).expect("csv root");
        assert!(r_csv.contains("Brent (Dekker-Brent)"));
        let r_tbl = run_root_benchmark_cli("cubic", "table", None).expect("table root");
        assert!(r_tbl.contains("Nonlinear Root-Finding Convergence Benchmark"));
        assert!(run_root_benchmark_cli("bad_preset", "table", None).is_err());

        let a_json =
            run_one_way_anova_cli("10,11,12;14,15,16;18,19,20", "json", None).expect("json anova");
        assert!(a_json.contains("\"calclab_one_way_anova_v1\""));
        let a_csv =
            run_one_way_anova_cli("10,11,12;14,15,16;18,19,20", "csv", None).expect("csv anova");
        assert!(a_csv.contains("eta_squared,omega_squared"));
        let a_tbl =
            run_one_way_anova_cli("10,11,12;14,15,16;18,19,20", "table", None).expect("table anova");
        assert!(a_tbl.contains("One-Way ANOVA Audit"));
        assert!(run_one_way_anova_cli("10,11,12", "table", None).is_err());
    }

    #[test]
    fn cli_matrix3_mann_whitney_and_spearman_run_table_json_and_csv() {
        let m_json = run_matrix3_diag_cli("4,1,1,1,3,0,1,0,2", "json", None).expect("json mat3");
        assert!(m_json.contains("\"calclab_mat3_diagnostics_v1\""));
        let m_tbl = run_matrix3_diag_cli("4,1,1,1,3,0,1,0,2", "table", None).expect("table mat3");
        assert!(m_tbl.contains("Symmetric Positive Definite (SPD)"));
        assert!(run_matrix3_diag_cli("1,2,3", "table", None).is_err());

        let mw_json =
            run_mann_whitney_cli("10,11,12,13,14;1,2,3,4,5", "json", None).expect("json mw");
        assert!(mw_json.contains("\"calclab_mann_whitney_u_v1\""));
        let mw_csv =
            run_mann_whitney_cli("10,11,12,13,14;1,2,3,4,5", "csv", None).expect("csv mw");
        assert!(mw_csv.contains("rank_biserial_r,cliff_delta"));
        let mw_tbl =
            run_mann_whitney_cli("10,11,12,13,14;1,2,3,4,5", "table", None).expect("table mw");
        assert!(mw_tbl.contains("Mann-Whitney U Non-Parametric Test"));

        let sp_json =
            run_spearman_cli("1,2,3,4,5;1,8,27,64,125", "json", None).expect("json spearman");
        assert!(sp_json.contains("\"calclab_spearman_rank_v1\""));
        let sp_csv =
            run_spearman_cli("1,2,3,4,5;1,8,27,64,125", "csv", None).expect("csv spearman");
        assert!(sp_csv.contains("n,rho,t_stat,df"));
        let sp_tbl =
            run_spearman_cli("1,2,3,4,5;1,8,27,64,125", "table", None).expect("table spearman");
        assert!(sp_tbl.contains("Spearman Rank Correlation Audit"));
    }

    #[test]
    fn cli_kruskal_wallis_and_poly_fit_run_table_json_and_csv() {
        let kw_json = run_kruskal_wallis_cli("1,2,3,4;10,11,12,13;20,21,22,23", "json", None)
            .expect("json kruskal-wallis");
        assert!(kw_json.contains("\"calclab_kruskal_wallis_v1\""));
        let kw_csv = run_kruskal_wallis_cli("1,2,3,4;10,11,12,13;20,21,22,23", "csv", None)
            .expect("csv kruskal-wallis");
        assert!(kw_csv.contains("h_adjusted,p_value,epsilon_squared"));
        let kw_tbl = run_kruskal_wallis_cli("1,2,3,4;10,11,12,13;20,21,22,23", "table", None)
            .expect("table kruskal-wallis");
        assert!(kw_tbl.contains("Kruskal-Wallis Non-Parametric H Test"));
        assert!(run_kruskal_wallis_cli("1,2,3", "table", None).is_err());

        let pf_json = run_poly_fit_cli(
            "-3,-2,-1,0,1,2,3;11,5,3,5,11,21,35",
            "json",
            None,
        )
        .expect("json poly-fit");
        assert!(pf_json.contains("\"calclab_poly_model_selection_v1\""));
        let pf_csv = run_poly_fit_cli(
            "-3,-2,-1,0,1,2,3;11,5,3,5,11,21,35",
            "csv",
            None,
        )
        .expect("csv poly-fit");
        assert!(pf_csv.contains("degree,n,params_k,rss,rmse"));
        let pf_tbl = run_poly_fit_cli(
            "-3,-2,-1,0,1,2,3;11,5,3,5,11,21,35",
            "table",
            None,
        )
        .expect("table poly-fit");
        assert!(pf_tbl.contains("Polynomial Least-Squares Model Selection"));
        assert!(run_poly_fit_cli("1,2;3,4", "table", None).is_err());
    }
}
